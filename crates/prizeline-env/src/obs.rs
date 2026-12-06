//! Fused observation packing: redacted card identities -> family token rows ->
//! optional served live mask -> non-truncating batch assembly into caller views.
//!
//! Every row is derived from `MatchState::visible_card_refs` (redacted), public
//! header accessors, and the chooser's own legal actions, so permuting cards
//! hidden from the chooser cannot change a single output cell. `F1a` only ever
//! carries anonymous hidden-zone counts (`card_id = 0`).

use prizeline_core::{
    Action, CardDefId, MAX_BOARD_SLOTS, MAX_CARDS, MatchSpec, MatchState, PromptKind, Seat,
    VisibleBoardSlotRefs, VisibleCardRef, active_slot, bench_slot,
    state::{
        COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED, COND_POISONED,
        SEAT_FLAG_ENERGY_ATTACHED, SEAT_FLAG_KO_DURING_OPP_LAST_TURN, SEAT_FLAG_RETREATED,
        SEAT_FLAG_STADIUM_PLAYED, SEAT_FLAG_SUPPORTER_PLAYED,
    },
};

use crate::EnvError;
use crate::adapter::{ActionMap, AdapterChoice};
use crate::schema::{ArrayId, DType, Family, PromptCode, ResolvedSchema, SemanticField as S};
use crate::vocab::VocabRemap;

/// Fixed `records[N, 14]` column order.
pub mod rec {
    pub const LIVE: usize = 0;
    pub const TERMINAL: usize = 1;
    pub const WINNER: usize = 2;
    pub const SELECT_PLAYER: usize = 3;
    pub const OPTION_COUNT: usize = 4;
    pub const SELECT_MIN: usize = 5;
    pub const SELECT_MAX: usize = 6;
    pub const BATCH_ROW: usize = 7;
    pub const TURN: usize = 8;
    pub const DECISION_INDEX: usize = 9;
    pub const PREFIX_LEN: usize = 10;
    pub const CAN_SUBMIT: usize = 11;
    pub const VISIBLE_COUNT: usize = 12;
    pub const ORDERED: usize = 13;
    pub const WIDTH: usize = 14;
}

/// CTDE bag widths (`opp_hand[B, 60]`, `own_prizes[B, 6]`).
pub const PRIV_HAND_WIDTH: usize = 60;
pub const PRIV_PRIZE_WIDTH: usize = 6;

/// Observation mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ObsMode {
    /// Strict `PlayerView`-equivalent redaction, no stochastic masking.
    NativePlayerView,
    /// Served live-mask transforms keyed by `(seed, seat, dec_idx)`.
    ServedLiveMasked(LiveMaskConfig),
}

/// Served live-mask parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveMaskConfig {
    /// Enabled `StaticZeroGroup::mask_flag` bits.
    pub mask_flags: u8,
    pub snapshot_belief: bool,
    pub selection_context: bool,
    /// Cumulative-threshold text-prompt masks on draw 0: context, select_type, effect id.
    pub text_context_masks: [(u32, u32); 3],
    /// Opponent discard id dropout probability (gate on draw 2, index from draw 3).
    pub opp_discard_dropout: (u32, u32),
    /// Emit zero `F3` rows (observed served contract: `F3` family count is 0).
    pub drop_f3: bool,
}

impl Default for LiveMaskConfig {
    fn default() -> Self {
        Self {
            mask_flags: crate::schema::mask_flags::ALL,
            snapshot_belief: true,
            selection_context: true,
            text_context_masks: [(3, 23), (12, 23), (20, 817)],
            opp_discard_dropout: (79, 1659),
            drop_f3: true,
        }
    }
}

/// Keyed live-mask PRNG constants.
pub const LIVE_MASK_PRIMES: [u32; 3] = [0x9E37_79B1, 0x85EB_CA77, 0xC2B2_AE3D];

/// Four uniform draws in `[0, 1)` keyed purely by `(seed, seat, dec_idx)`:
/// a 32-bit multiply-xorshift avalanche over the three keyed primes. Identical
/// keys always produce identical draws on every host and thread.
pub fn live_mask_draws(seed: u64, seat: u32, dec_idx: u64) -> [f64; 4] {
    let [p1, p2, p3] = LIVE_MASK_PRIMES;
    let mut out = [0.0; 4];
    for (k, o) in out.iter_mut().enumerate() {
        let mut h = (seed as u32).wrapping_mul(p1) ^ ((seed >> 32) as u32).wrapping_mul(p2);
        h = h.rotate_left(13).wrapping_add(seat.wrapping_mul(p2));
        h ^= (dec_idx as u32).wrapping_mul(p3) ^ ((dec_idx >> 32) as u32).wrapping_mul(p1);
        h = h.rotate_left(17).wrapping_add((k as u32 + 1).wrapping_mul(p3));
        h ^= h >> 15;
        h = h.wrapping_mul(p2);
        h ^= h >> 13;
        h = h.wrapping_mul(p3);
        h ^= h >> 16;
        *o = f64::from(h) / 4_294_967_296.0;
    }
    out
}

/// Live-mask key of one decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MaskKey {
    pub seed: u64,
    pub seat: u32,
    pub dec_idx: u64,
}

/// Typed cell storage for one encoded array (rows x width, row-major).
#[derive(Debug, Clone, PartialEq)]
pub enum Cells {
    Int(Vec<i32>),
    Float(Vec<f32>),
}

/// One decision's encoded family rows in final schema column layout.
#[derive(Debug, Clone, PartialEq)]
pub struct EncodedObs {
    /// Rows per family (`F5, F2, F1a, F1b, F4, F3`).
    pub counts: [u32; 6],
    /// Indexed by `ArrayId`.
    pub cells: Vec<Cells>,
}

impl EncodedObs {
    /// Sequence length contribution (`F5 + F2 + F1a + F1b + F4`).
    pub fn seq_rows(&self) -> u32 {
        self.counts[..5].iter().sum()
    }
}

/// Inputs describing one decision to encode.
pub(crate) struct DecisionView<'a> {
    pub st: &'a MatchState,
    pub spec: &'a MatchSpec,
    pub ext: &'a [i32; MAX_CARDS],
    pub viewer: Seat,
    pub map: &'a ActionMap,
    pub key: MaskKey,
    pub dec_idx: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CardSrc {
    OwnHand,
    OwnLooking,
    OppHand,
    Stadium,
    PreEvo(usize),
    Energy(usize),
    Tool(usize),
    OwnDiscard,
    OppDiscard,
    OwnLost,
    OppLost,
}

struct CardRow {
    r: VisibleCardRef,
    src: CardSrc,
    zone: i32,
    owner: i32,
    parent: Option<usize>,
}

#[derive(Debug, Clone, Copy)]
struct RowRef {
    fam: Family,
    idx: usize,
}

#[derive(Default)]
struct F4Row {
    ty: i32,
    area: i32,
    src: Option<RowRef>,
    tgt: Option<RowRef>,
    attack_id: i32,
    number: Option<i32>,
    ordinal: Option<i32>,
}

struct Writer<'a> {
    schema: &'a ResolvedSchema,
    cells: Vec<Cells>,
}

impl<'a> Writer<'a> {
    fn new(schema: &'a ResolvedSchema, counts: &[u32; 6]) -> Self {
        let cells = ArrayId::ALL
            .iter()
            .map(|&a| {
                let n = counts[a.family() as usize] as usize * schema.width(a);
                if a.dtype().is_float() {
                    Cells::Float(vec![0.0; n])
                } else {
                    Cells::Int(vec![0; n])
                }
            })
            .collect();
        Self { schema, cells }
    }

    fn put(&mut self, arr: ArrayId, row: usize, col: usize, v: f64) {
        let idx = row * self.schema.width(arr) + col;
        match &mut self.cells[arr as usize] {
            Cells::Int(c) => c[idx] = v as i32,
            Cells::Float(c) => c[idx] = v as f32,
        }
    }

    #[inline]
    fn set(&mut self, row: usize, field: S, v: f64) {
        if let Some((arr, col, valid)) = self.schema.lookup[field as usize] {
            self.put(arr, row, col as usize, v);
            if let Some((varr, vcol)) = valid {
                self.put(varr, row, vcol as usize, 1.0);
            }
        }
    }

}

fn b(v: bool) -> f64 {
    if v { 1.0 } else { 0.0 }
}

struct OptionRows<'a> {
    bodies: Vec<(usize, &'a VisibleBoardSlotRefs)>,
    cards: Vec<CardRow>,
    f4: Vec<F4Row>,
    slot_row: [usize; MAX_BOARD_SLOTS],
}

fn board_row(rows: &[usize; MAX_BOARD_SLOTS], slot: usize) -> Option<RowRef> {
    let &idx = rows.get(slot)?;
    (idx != usize::MAX).then_some(RowRef {
        fam: Family::F2,
        idx,
    })
}

fn option_rows<'a>(
    d: &crate::SchemaDescriptor,
    vocab: &VocabRemap,
    dv: &DecisionView<'_>,
    vis: &'a prizeline_core::VisibleCardRefs,
) -> OptionRows<'a> {
    let st = dv.st;
    let viewer = dv.viewer;
    let opp = viewer.opponent();
    let rel = |seat: Seat| if seat == viewer { 0 } else { 1 };
    // ---- F2 bodies: viewer's Active, Bench, then opponent's.
    let mut bodies: Vec<(usize, &VisibleBoardSlotRefs)> = Vec::with_capacity(MAX_BOARD_SLOTS);
    let mut slot_row = [usize::MAX; MAX_BOARD_SLOTS];
    for seat in [viewer, opp] {
        let act = active_slot(seat);
        for slot in act..act + 9 {
            if let Some(body) = &vis.board[slot] {
                slot_row[slot] = bodies.len();
                bodies.push((slot, body));
            }
        }
    }

    // ---- F1b seen cards.
    let z = d.zone_codes;
    let mut cards: Vec<CardRow> = Vec::with_capacity(64);
    let mut push_all = |list: &[VisibleCardRef], src, zone, owner, parent| {
        for &r in list {
            cards.push(CardRow {
                r,
                src,
                zone,
                owner,
                parent,
            });
        }
    };
    push_all(&vis.own_hand, CardSrc::OwnHand, z.hand, 0, None);
    push_all(&vis.own_revealed, CardSrc::OwnLooking, z.looking, 0, None);
    push_all(&vis.opp_revealed_hand, CardSrc::OppHand, z.hand, 1, None);
    if let Some((r, owner)) = vis.stadium {
        push_all(&[r], CardSrc::Stadium, z.stadium, rel(owner), None);
    }
    for (i, &(slot, body)) in bodies.iter().enumerate() {
        let owner = rel(prizeline_core::state::slot_owner(slot));
        push_all(&body.under_evolutions, CardSrc::PreEvo(slot), z.attached, owner, Some(i));
        push_all(&body.attached_energy, CardSrc::Energy(slot), z.attached, owner, Some(i));
        push_all(&body.attached_tools, CardSrc::Tool(slot), z.attached, owner, Some(i));
    }
    push_all(&vis.own_discard, CardSrc::OwnDiscard, z.discard, 0, None);
    push_all(&vis.opp_discard, CardSrc::OppDiscard, z.discard, 1, None);
    push_all(&vis.own_lost, CardSrc::OwnLost, z.discard, 0, None);
    push_all(&vis.opp_lost, CardSrc::OppLost, z.discard, 1, None);

    // ---- F4 options.
    let prompt = st.prompt_kind();
    let own_act = active_slot(viewer);
    let body_ref = |slot| board_row(&slot_row, slot);
    let card_ref = |pred: &dyn Fn(&CardRow) -> bool| {
        cards.iter().position(pred).map(|idx| RowRef {
            fam: Family::F1b,
            idx,
        })
    };
    let a = d.area_codes;
    let t = d.f4_types;
    let slot_area = |slot: usize| {
        if slot == active_slot(Seat::P0) || slot == active_slot(Seat::P1) {
            a.active
        } else {
            a.bench
        }
    };
    let hand_card = |def: CardDefId| card_ref(&|c| c.src == CardSrc::OwnHand && c.r.def_id == def);
    let mut f4: Vec<F4Row> = Vec::with_capacity(dv.map.visible_count());
    for &choice in &dv.map.options {
        let row = match choice {
            AdapterChoice::VirtualRetreat => F4Row {
                ty: t.retreat,
                area: a.active,
                src: body_ref(own_act),
                ..F4Row::default()
            },
            AdapterChoice::Native(action) => match action {
                Action::SetupPlaceActive { def_id } | Action::SetupPlaceBench { def_id } => F4Row {
                    ty: t.card,
                    area: a.hand,
                    src: hand_card(def_id),
                    ..F4Row::default()
                },
                Action::PlayBasicToBench { def_id } | Action::PlayTrainer { def_id } => F4Row {
                    ty: t.play,
                    area: a.hand,
                    src: hand_card(def_id),
                    ..F4Row::default()
                },
                Action::Evolve { def_id, slot } => F4Row {
                    ty: t.evolve,
                    area: a.hand,
                    src: hand_card(def_id),
                    tgt: body_ref(slot as usize),
                    ..F4Row::default()
                },
                Action::AttachEnergy { def_id, slot } | Action::AttachTool { def_id, slot } => {
                    F4Row {
                        ty: t.attach,
                        area: a.hand,
                        src: hand_card(def_id),
                        tgt: body_ref(slot as usize),
                        ..F4Row::default()
                    }
                }
                Action::UseAbility { slot } => F4Row {
                    ty: t.ability,
                    area: slot_area(slot as usize),
                    src: body_ref(slot as usize),
                    ..F4Row::default()
                },
                Action::Retreat { bench_slot } if dv.map.retreat_sub_prompt => F4Row {
                    ty: t.card,
                    area: a.bench,
                    src: body_ref(bench_slot as usize),
                    ..F4Row::default()
                },
                Action::Retreat { bench_slot } => F4Row {
                    ty: t.retreat,
                    area: a.bench,
                    src: body_ref(own_act),
                    tgt: body_ref(bench_slot as usize),
                    ..F4Row::default()
                },
                Action::Attack { attack_idx } => {
                    let attack_id = vis.board[own_act]
                        .as_ref()
                        .and_then(|b| b.root)
                        .map_or(0, |r| vocab.attack_id(r.ext_id, r.def_id, attack_idx as usize));
                    F4Row {
                        ty: t.attack,
                        area: a.active,
                        src: body_ref(own_act),
                        attack_id,
                        ..F4Row::default()
                    }
                }
                Action::EndTurn => F4Row {
                    ty: t.end,
                    ..F4Row::default()
                },
                Action::Done => F4Row {
                    ty: t.submit,
                    ..F4Row::default()
                },
                Action::ChooseSlot { slot } => F4Row {
                    ty: t.card,
                    area: slot_area(slot as usize),
                    src: body_ref(slot as usize),
                    ..F4Row::default()
                },
                Action::ChooseCardDef { def_id } => {
                    let order: &[fn(CardSrc, Seat) -> bool] = match prompt {
                        PromptKind::ChooseDeckSearchCard | PromptKind::ChooseTopDeckKeep => {
                            &[|s, _| s == CardSrc::OwnLooking]
                        }
                        PromptKind::ChooseRetreatEnergy => {
                            &[|s, v| s == CardSrc::Energy(active_slot(v))]
                        }
                        PromptKind::ChooseOpponentEnergyCard => &[|s, v| {
                            matches!(s, CardSrc::Energy(slot)
                                if prizeline_core::state::slot_owner(slot) != v)
                        }],
                        _ => &[
                            |s, _| s == CardSrc::OwnLooking,
                            |s, _| s == CardSrc::OwnHand,
                            |s, _| s == CardSrc::OwnDiscard,
                            |s, v| {
                                matches!(s, CardSrc::Energy(slot)
                                    if prizeline_core::state::slot_owner(slot) == v)
                            },
                            |s, _| matches!(s, CardSrc::Energy(_) | CardSrc::Tool(_)),
                            |s, _| s == CardSrc::OppDiscard,
                            |s, _| s == CardSrc::OppHand,
                        ],
                    };
                    let src = order
                        .iter()
                        .find_map(|p| card_ref(&|c| c.r.def_id == def_id && p(c.src, viewer)));
                    let (ty, area) = match src.map(|r| cards[r.idx].src) {
                        Some(CardSrc::Energy(_)) => (t.energy_card, a.energy),
                        Some(CardSrc::Tool(_)) => (t.tool_card, a.tool),
                        Some(CardSrc::OwnHand | CardSrc::OppHand) => (t.card, a.hand),
                        Some(CardSrc::OwnDiscard | CardSrc::OppDiscard) => (t.card, a.trash),
                        Some(CardSrc::OwnLooking) | None => (t.card, a.deck),
                        Some(_) => (t.card, a.trash),
                    };
                    F4Row {
                        ty,
                        area,
                        src,
                        ..F4Row::default()
                    }
                }
                Action::ChooseCount { count } => F4Row {
                    ty: t.number,
                    number: Some(i32::from(count)),
                    ..F4Row::default()
                },
                Action::ChoosePrizeIndex { index } => F4Row {
                    ty: t.card,
                    area: a.prize,
                    src: Some(RowRef {
                        fam: Family::F1a,
                        idx: 1,
                    }),
                    ordinal: Some(i32::from(index)),
                    ..F4Row::default()
                },
            },
        };
        f4.push(row);
    }
    if dv.map.submit.is_some() {
        f4.push(F4Row {
            ty: t.submit,
            ..F4Row::default()
        });
    }

    OptionRows { bodies, cards, f4, slot_row }
}

/// One adapter column in public area-relative coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LegalOption {
    pub kind: i32,
    pub area: i32,
    pub index: i32,
    pub in_play_area: i32,
    pub in_play_index: i32,
    pub attack_id: i32,
}

pub(crate) fn legal_options(
    d: &crate::SchemaDescriptor,
    vocab: &VocabRemap,
    dv: &DecisionView<'_>,
) -> Vec<LegalOption> {
    let vis = dv.st.visible_card_refs(dv.spec, dv.viewer, dv.ext);
    let rows = option_rows(d, vocab, dv, &vis);
    let body = |i: usize| {
        let slot = rows.bodies[i].0;
        let local = slot - active_slot(prizeline_core::state::slot_owner(slot));
        if local == 0 {
            (d.area_codes.active, 0)
        } else {
            (d.area_codes.bench, local as i32 - 1)
        }
    };
    rows.f4
        .iter()
        .map(|r| {
            let mut target = r.tgt.map(|t| body(t.idx));
            let index = match r.src {
                Some(RowRef {
                    fam: Family::F1b,
                    idx,
                }) => {
                    let card = &rows.cards[idx];
                    target = target.or_else(|| card.parent.map(body));
                    rows.cards[..idx]
                        .iter()
                        .filter(|c| c.src == card.src)
                        .count() as i32
                }
                Some(RowRef {
                    fam: Family::F2,
                    idx,
                }) => body(idx).1,
                _ => r.ordinal.or(r.number).unwrap_or(0),
            };
            let (in_play_area, in_play_index) = target.unwrap_or((-1, -1));
            let area = if r.src.is_some() { r.area } else { -1 };
            let area = if r.ty == d.f4_types.retreat { -1 } else { area };
            let index = if area == -1 && r.number.is_none() {
                -1
            } else {
                index
            };
            let attack_id = if r.ty == d.f4_types.attack {
                r.attack_id
            } else {
                -1
            };
            LegalOption {
                kind: r.ty,
                area,
                index,
                in_play_area,
                in_play_index,
                attack_id,
            }
        })
        .collect()
}

/// Encode one decision for its chooser.
pub(crate) fn encode_decision(
    schema: &ResolvedSchema,
    vocab: &VocabRemap,
    mode: &ObsMode,
    dv: &DecisionView<'_>,
) -> EncodedObs {
    let d = &schema.desc;
    let (st, spec, viewer) = (dv.st, dv.spec, dv.viewer);
    let opp = viewer.opponent();
    let vis = st.visible_card_refs(spec, viewer, dv.ext);
    let masked = match mode {
        ObsMode::ServedLiveMasked(c) => Some(*c),
        ObsMode::NativePlayerView => None,
    };
    let draws = live_mask_draws(dv.key.seed, dv.key.seat, dv.key.dec_idx);
    let rel = |seat: Seat| if seat == viewer { 0 } else { 1 };

    let OptionRows { bodies, cards, f4, slot_row } = option_rows(d, vocab, dv, &vis);
    let z = d.zone_codes;
    let prompt = st.prompt_kind();
    let body_ref = |slot| board_row(&slot_row, slot);
    // ---- F1a anonymous hidden-zone counts.
    // A full own-deck search reveals the whole deck in `own_revealed` (LOOKING rows).
    let searching_own_deck = matches!(
        st.prompt_kind(),
        PromptKind::ChooseDeckSearchCard | PromptKind::VmChooseCardDef
    ) && vis.own_deck_len > 0
        && vis.own_revealed.len() == vis.own_deck_len as usize;
    let snapshot = masked.is_some_and(|m| m.snapshot_belief);
    let own_deck_shown = if snapshot && searching_own_deck {
        0
    } else {
        vis.own_deck_len
    };
    let hidden: [(i32, i32, u8); 5] = [
        (z.deck, 0, own_deck_shown),
        (z.prizes, 0, vis.own_prizes_len),
        (z.hand, 1, vis.opp_hand_len),
        (z.deck, 1, vis.opp_deck_len),
        (z.prizes, 1, vis.opp_prizes_len),
    ];

    // ---- F3 body attacks.
    struct AtkRow {
        body: usize,
        ordinal: usize,
        id: i32,
        cost_met: bool,
    }
    let mut f3: Vec<AtkRow> = Vec::new();
    if !masked.is_some_and(|m| m.drop_f3) {
        for (i, &(slot, body)) in bodies.iter().enumerate() {
            let Some(root) = body.root else { continue };
            let def = spec.def(root.def_id);
            let pool = st.attached_energy_pool(spec, slot);
            for (ordinal, atk) in def.attacks.iter().enumerate() {
                if let Some(atk) = atk {
                    f3.push(AtkRow {
                        body: i,
                        ordinal,
                        id: vocab.attack_id(root.ext_id, root.def_id, ordinal),
                        cost_met: atk.cost.is_satisfied_by_pool(&pool),
                    });
                }
            }
        }
    }

    // ---- F5 tokens.
    let tk = d.f5_tokens;
    let f5_tokens: [(i32, i32); 9] = [
        (tk.readout, 0),
        (tk.prize_race, 0),
        (tk.turn_state, 0),
        (tk.selection, 0),
        (tk.opponent_summary, 1),
        (tk.player_state, 0),
        (tk.player_state, 1),
        (tk.turn_history, 0),
        (tk.resolution, 0),
    ];

    let counts = [
        f5_tokens.len() as u32,
        bodies.len() as u32,
        hidden.len() as u32,
        cards.len() as u32,
        f4.len() as u32,
        f3.len() as u32,
    ];
    let mut offset = [0usize; 6];
    let mut acc = 0usize;
    for fam in d.token_family_order {
        offset[fam as usize] = acc;
        acc += counts[fam as usize] as usize;
    }
    let abs = |r: Option<RowRef>| r.map_or(-1.0, |r| (offset[r.fam as usize] + r.idx) as f64);

    let mut w = Writer::new(schema, &counts);

    // F2.
    for (i, &(slot, body)) in bodies.iter().enumerate() {
        let owner_seat = prizeline_core::state::slot_owner(slot);
        let is_active = slot == active_slot(owner_seat);
        w.set(i, S::F2ParentRow, -1.0);
        w.set(i, S::F2Zone, f64::from(if is_active { z.active } else { z.bench }));
        w.set(i, S::F2Owner, f64::from(rel(owner_seat)));
        w.set(i, S::F2Multiplicity, 1.0);
        w.set(i, S::F2IsActive, b(is_active));
        let Some(root) = body.root else {
            w.set(i, S::F2FaceDown, 1.0);
            continue;
        };
        let meta = vocab.meta(root.def_id);
        let def = spec.def(root.def_id);
        w.set(i, S::F2EvidenceBacked, 1.0);
        w.set(i, S::F2CardId, f64::from(root.ext_id));
        for (k, field) in [S::F2AttackId0, S::F2AttackId1].into_iter().enumerate() {
            if def.attacks[k].is_some() {
                w.set(i, field, f64::from(vocab.attack_id(root.ext_id, root.def_id, k)));
            }
        }
        let sc = body.special_conditions;
        w.set(i, S::F2CondAsleep, b(sc & COND_ASLEEP != 0));
        w.set(i, S::F2CondBurned, b(sc & COND_BURNED != 0));
        w.set(i, S::F2CondConfused, b(sc & COND_CONFUSED != 0));
        w.set(i, S::F2CondParalyzed, b(sc & COND_PARALYZED != 0));
        w.set(i, S::F2CondPoisoned, b(sc & COND_POISONED != 0));
        w.set(i, S::F2Element, f64::from(meta.element));
        w.set(i, S::F2Stage, f64::from(meta.stage));
        w.set(i, S::F2Weakness, def.weakness.map_or(-1.0, |e| f64::from(e as u8)));
        w.set(i, S::F2Resistance, def.resistance.map_or(-1.0, |e| f64::from(e as u8)));
        w.set(i, S::F2HasRuleBox, b(meta.rule_box));
        w.set(i, S::F2IsTera, b(meta.tera));
        w.set(i, S::F2AbilityUsed, b(body.ability_used_mask != 0));
        w.set(i, S::F2EnteredThisTurn, b(body.turn_entered == st.turn()));
        w.set(i, S::F2HasTool, b(!body.attached_tools.is_empty()));
        w.set(i, S::F2EvolutionDepth, body.under_evolutions.len() as f64);
        let max_hp = f64::from(meta.max_hp);
        let dmg = f64::from(body.damage);
        w.set(i, S::F2Hp, (max_hp - dmg).max(0.0));
        w.set(i, S::F2MaxHp, max_hp);
        w.set(i, S::F2DamageFrac, if max_hp > 0.0 { dmg / max_hp } else { 0.0 });
        w.set(i, S::F2Damage, dmg);
        let pool = st.attached_energy_pool(spec, slot);
        let fields = [
            S::F2Energy0,
            S::F2Energy1,
            S::F2Energy2,
            S::F2Energy3,
            S::F2Energy4,
            S::F2Energy5,
            S::F2Energy6,
            S::F2Energy7,
            S::F2Energy8,
            S::F2Energy9,
        ];
        let mut total = 0.0;
        for (k, field) in fields.into_iter().enumerate() {
            w.set(i, field, f64::from(pool[k]));
            total += f64::from(pool[k]);
        }
        w.set(i, S::F2EnergyTotal, total);
        w.set(i, S::F2RetreatCost, f64::from(st.effective_retreat_cost(spec, slot)));
        w.set(i, S::F2PrizeValue, f64::from(meta.prize_value));
        w.set(
            i,
            S::F2AttachedCount,
            (body.attached_energy.len() + body.attached_tools.len()) as f64,
        );
    }

    // F1a.
    for (i, &(zone, owner, count)) in hidden.iter().enumerate() {
        w.set(i, S::F1aCardId, 0.0);
        w.set(i, S::F1aParentRow, -1.0);
        w.set(i, S::F1aZone, f64::from(zone));
        w.set(i, S::F1aOwner, f64::from(owner));
        w.set(i, S::F1aMultiplicity, f64::from(count));
        w.set(i, S::F1aEvidenceBacked, b(snapshot));
        w.set(i, S::F1aDeckPosition, 0.0);
        w.set(i, S::F1aSegmentPos, i as f64);
        w.set(i, S::F1aSegmentSize, f64::from(count));
    }

    // F1b.
    let mut opp_discard_rows: Vec<usize> = Vec::new();
    for (i, c) in cards.iter().enumerate() {
        let meta = vocab.meta(c.r.def_id);
        w.set(i, S::F1bCardId, f64::from(c.r.ext_id));
        w.set(i, S::F1bParentRow, abs(c.parent.map(|idx| RowRef { fam: Family::F2, idx })));
        w.set(i, S::F1bZone, f64::from(c.zone));
        w.set(i, S::F1bOwner, f64::from(c.owner));
        w.set(i, S::F1bMultiplicity, 1.0);
        w.set(i, S::F1bEvidenceBacked, 1.0);
        w.set(i, S::F1bSupertype, f64::from(meta.supertype));
        w.set(i, S::F1bTrainerKind, f64::from(meta.trainer_kind));
        w.set(i, S::F1bIsAttachedEnergy, b(matches!(c.src, CardSrc::Energy(_))));
        w.set(i, S::F1bIsAttachedTool, b(matches!(c.src, CardSrc::Tool(_))));
        w.set(i, S::F1bIsPreEvolution, b(matches!(c.src, CardSrc::PreEvo(_))));
        w.set(i, S::F1bIsLost, b(matches!(c.src, CardSrc::OwnLost | CardSrc::OppLost)));
        w.set(i, S::F1bEnergyProvides, f64::from(meta.energy_provides));
        w.set(i, S::F1bIsAceSpec, b(meta.ace_spec));
        w.set(i, S::F1bEnergyUnits, f64::from(meta.energy_amount));
        if c.src == CardSrc::OppDiscard {
            opp_discard_rows.push(i);
        }
    }

    // F4.
    let eligible = d.f4_eligible_col as usize;
    for (i, r) in f4.iter().enumerate() {
        w.set(i, S::F4AttackId, f64::from(r.attack_id));
        w.set(i, S::F4SrcRow, abs(r.src));
        w.set(i, S::F4TgtRow, abs(r.tgt));
        w.set(i, S::F4Type, f64::from(r.ty));
        w.set(i, S::F4Area, f64::from(r.area));
        w.set(i, S::F4MaskCount, 0.0);
        w.set(i, S::F4MaskNumber, b(r.number.is_some()));
        w.set(i, S::F4MaskOrdinal, b(r.ordinal.is_some()));
        w.set(i, S::F4Selected, 0.0);
        w.set(i, S::F4Count, 1.0);
        w.set(i, S::F4Number, f64::from(r.number.unwrap_or(0)));
        w.set(i, S::F4OptionOrdinal, f64::from(r.ordinal.unwrap_or(0)));
        // Every emitted option is legal by construction.
        w.put(ArrayId::F4Int8, i, eligible, 1.0);
    }

    // F3.
    for (i, r) in f3.iter().enumerate() {
        w.set(i, S::F3AttackId, f64::from(r.id));
        w.set(i, S::F3AttackOrdinal, r.ordinal as f64);
        w.set(i, S::F3ParentRow, abs(Some(RowRef { fam: Family::F2, idx: r.body })));
        w.set(i, S::F3CostMet, b(r.cost_met));
    }

    // F5.
    for (i, &(token, owner)) in f5_tokens.iter().enumerate() {
        w.set(i, S::F5Token, f64::from(token));
        w.set(i, S::F5Owner, f64::from(owner));
    }
    let code: PromptCode = if dv.map.retreat_sub_prompt {
        d.retreat_bench_prompt
    } else {
        d.prompt_codes[prompt as usize]
    };
    let (mut select_type, mut context) = (code.select_type, code.context);
    let sc = d.selection_contexts;
    if masked.is_some_and(|m| m.selection_context) {
        let m = masked.expect("masked");
        if context == sc.setup.0 || context == sc.setup.1 {
            select_type = 0;
        }
        if context == sc.switch {
            context = sc.promotion;
        }
        if d.text_prompt_types.contains(&select_type) {
            let p = |(n, den): (u32, u32)| f64::from(n) / f64::from(den.max(1));
            // Third bucket masks the select-effect id, which this packer never sets.
            let [p0, p1, _] = m.text_context_masks.map(p);
            let u = draws[0];
            if u < p0 {
                context = 0;
            } else if u < p0 + p1 {
                select_type = 0;
            }
        }
    }
    let flags = st.seat_flags(viewer);
    let in_damage_context = context == sc.damage_counter.0 || context == sc.damage_counter.1;
    let bench_count = |seat: Seat| {
        (0..st.bench_limit(seat) as usize)
            .filter(|&k| vis.board[bench_slot(seat, k)].is_some())
            .count() as f64
    };
    let mull = st.mulligan_counts();
    // READOUT.
    let r = 0;
    w.set(r, S::ReadoutPhase, f64::from(st.phase() as u8));
    w.set(r, S::ReadoutChooserIsSelf, b(st.chooser() == viewer));
    w.set(r, S::ReadoutActiveIsSelf, b(st.active_seat() == viewer));
    w.set(r, S::ReadoutDecisionIndex, f64::from(dv.dec_idx));
    // PRIZE_RACE.
    let r = 1;
    w.set(r, S::OwnPrizesLeft, f64::from(vis.own_prizes_len));
    w.set(r, S::OppPrizesLeft, f64::from(vis.opp_prizes_len));
    // TURN_STATE.
    let r = 2;
    w.set(r, S::TurnNumber, f64::from(st.turn()));
    w.set(r, S::EnergyAttachedThisTurn, b(flags & SEAT_FLAG_ENERGY_ATTACHED != 0));
    w.set(r, S::SupporterPlayedThisTurn, b(flags & SEAT_FLAG_SUPPORTER_PLAYED != 0));
    w.set(r, S::RetreatedThisTurn, b(flags & SEAT_FLAG_RETREATED != 0));
    w.set(r, S::StadiumPlayedThisTurn, b(flags & SEAT_FLAG_STADIUM_PLAYED != 0));
    w.set(r, S::KoDuringOppLastTurn, b(flags & SEAT_FLAG_KO_DURING_OPP_LAST_TURN != 0));
    if let Some((stadium, _)) = vis.stadium {
        w.set(r, S::StadiumExtId, f64::from(stadium.ext_id));
    }
    // SELECTION.
    let r = 3;
    w.set(r, S::SelectType, f64::from(select_type));
    w.set(r, S::SelectContext, f64::from(context));
    w.set(r, S::SelectMin, b(!dv.map.can_submit()));
    w.set(r, S::SelectMax, 1.0);
    w.set(r, S::SelectOptionCount, dv.map.option_count() as f64);
    if in_damage_context || masked.is_none() {
        w.set(r, S::RemainDamageCounter, 0.0);
    }
    // OPPONENT_SUMMARY.
    let r = 4;
    w.set(r, S::OppHandCount, f64::from(vis.opp_hand_len));
    w.set(r, S::OppDeckCount, f64::from(vis.opp_deck_len));
    w.set(r, S::OppDiscardCount, vis.opp_discard.len() as f64);
    w.set(r, S::OppBenchCount, bench_count(opp));
    // PLAYER_STATE x2.
    let ps = [
        (
            5,
            viewer,
            vis.own_hand.len(),
            own_deck_shown,
            vis.own_discard.len(),
            vis.own_lost.len(),
            vis.own_prizes_len,
        ),
        (
            6,
            opp,
            vis.opp_hand_len as usize,
            vis.opp_deck_len,
            vis.opp_discard.len(),
            vis.opp_lost.len(),
            vis.opp_prizes_len,
        ),
    ];
    for (r, seat, hand, deck, discard, lost, prizes) in ps {
        w.set(r, S::PsHandCount, hand as f64);
        w.set(r, S::PsDeckCount, f64::from(deck));
        w.set(r, S::PsDiscardCount, discard as f64);
        w.set(r, S::PsLostCount, lost as f64);
        w.set(r, S::PsPrizesLeft, f64::from(prizes));
        w.set(r, S::PsBenchCount, bench_count(seat));
        w.set(r, S::PsMulliganCount, f64::from(mull[seat as usize]));
    }
    // TURN_HISTORY (row 7) carries only its header: no per-turn history is tracked.
    // RESOLUTION.
    let r = 8;
    if let Some([stage, src, dst]) = st.prompt_context(spec) {
        w.set(r, S::PromptSubstage, f64::from(stage));
        if src != prizeline_core::NONE_U8 {
            w.set(r, S::PromptSrcSlot, abs(body_ref(src as usize)));
        }
        if dst != prizeline_core::NONE_U8 {
            w.set(r, S::PromptDstSlot, abs(body_ref(dst as usize)));
        }
    }

    // ---- Served live-mask stochastic + static transforms.
    if let Some(m) = masked {
        let (n, den) = m.opp_discard_dropout;
        if !opp_discard_rows.is_empty() && draws[2] < f64::from(n) / f64::from(den.max(1)) {
            let k = ((draws[3] * opp_discard_rows.len() as f64) as usize)
                .min(opp_discard_rows.len() - 1);
            w.set(opp_discard_rows[k], S::F1bCardId, 0.0);
        }
        for g in &d.static_zero_groups {
            if m.mask_flags & g.mask_flag == 0 {
                continue;
            }
            let fam = g.array_id.family();
            for row in 0..counts[fam as usize] as usize {
                if g.token_filter >= 0
                    && f5_tokens.get(row).is_none_or(|t| t.0 != i32::from(g.token_filter))
                {
                    continue;
                }
                for &col in &g.col_indices {
                    w.put(g.array_id, row, col as usize, 0.0);
                }
            }
        }
    }

    EncodedObs {
        counts,
        cells: w.cells,
    }
}

// ---------------------------------------------------------------------------
// Output views and non-truncating batch assembly.
// ---------------------------------------------------------------------------

/// Per-call output metadata (`req_cap` / `actual_cap` indexed by `Family`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OutMeta {
    pub active_count: u32,
    pub seq_len: u32,
    pub req_cap: [u32; 6],
    pub actual_cap: [u32; 6],
}

/// One typed caller-owned data array, laid out `[batch_cap, row_cap, width]`.
#[derive(Debug)]
pub enum ArrayBuf<'a> {
    I8(&'a mut [i8]),
    I16(&'a mut [i16]),
    I32(&'a mut [i32]),
    F16(&'a mut [u16]),
    F32(&'a mut [f32]),
}

impl ArrayBuf<'_> {
    fn len(&self) -> usize {
        match self {
            ArrayBuf::I8(s) => s.len(),
            ArrayBuf::I16(s) => s.len(),
            ArrayBuf::I32(s) => s.len(),
            ArrayBuf::F16(s) => s.len(),
            ArrayBuf::F32(s) => s.len(),
        }
    }

    fn dtype(&self) -> DType {
        match self {
            ArrayBuf::I8(_) => DType::I8,
            ArrayBuf::I16(_) => DType::I16,
            ArrayBuf::I32(_) => DType::I32,
            ArrayBuf::F16(_) => DType::F16,
            ArrayBuf::F32(_) => DType::F32,
        }
    }

    fn zero(&mut self, range: core::ops::Range<usize>) {
        match self {
            ArrayBuf::I8(s) => s[range].fill(0),
            ArrayBuf::I16(s) => s[range].fill(0),
            ArrayBuf::I32(s) => s[range].fill(0),
            ArrayBuf::F16(s) => s[range].fill(0),
            ArrayBuf::F32(s) => s[range].fill(0.0),
        }
    }

    fn copy_from(&mut self, at: usize, cells: &Cells) {
        match (self, cells) {
            (ArrayBuf::I8(s), Cells::Int(c)) => {
                for (d, &v) in s[at..at + c.len()].iter_mut().zip(c) {
                    *d = v.clamp(i32::from(i8::MIN), i32::from(i8::MAX)) as i8;
                }
            }
            (ArrayBuf::I16(s), Cells::Int(c)) => {
                for (d, &v) in s[at..at + c.len()].iter_mut().zip(c) {
                    *d = v.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
                }
            }
            (ArrayBuf::I32(s), Cells::Int(c)) => s[at..at + c.len()].copy_from_slice(c),
            (ArrayBuf::F16(s), Cells::Float(c)) => {
                for (d, &v) in s[at..at + c.len()].iter_mut().zip(c) {
                    *d = f32_to_f16_bits(v);
                }
            }
            (ArrayBuf::F32(s), Cells::Float(c)) => s[at..at + c.len()].copy_from_slice(c),
            _ => unreachable!("dtype checked at view validation"),
        }
    }
}

/// Caller-owned output view for one lane group (`n` = group slot count).
#[derive(Debug)]
pub struct OutView<'a> {
    /// `[n, 14]`.
    pub records: &'a mut [i32],
    /// `[n]` (first `active_count` valid): global slot ids.
    pub active_slots: &'a mut [i64],
    /// `[n]` (first `active_count` valid): acting seat per batch row.
    pub acting_seats: &'a mut [i64],
    /// `[n, 6]`.
    pub family_count: &'a mut [i32],
    /// Indexed by `ArrayId`, each `[n, row_caps[family], width]`.
    pub arrays: Vec<ArrayBuf<'a>>,
    pub row_caps: [u32; 6],
    /// `[n, 60]`, written when the pool packs CTDE bags.
    pub priv_opp_hand: Option<&'a mut [i32]>,
    /// `[n, 6]`.
    pub priv_own_prizes: Option<&'a mut [i32]>,
    pub meta: OutMeta,
}

/// Owned backing storage for an `OutView` (tests, benches, safe callers).
#[derive(Debug, Clone, PartialEq)]
pub struct OutBuffers {
    pub n: usize,
    pub records: Vec<i32>,
    pub active_slots: Vec<i64>,
    pub acting_seats: Vec<i64>,
    pub family_count: Vec<i32>,
    pub i8s: Vec<Vec<i8>>,
    pub i16s: Vec<Vec<i16>>,
    pub i32s: Vec<Vec<i32>>,
    pub f16s: Vec<Vec<u16>>,
    pub f32s: Vec<Vec<f32>>,
    pub row_caps: [u32; 6],
    pub widths: [u16; ArrayId::COUNT],
    pub priv_opp_hand: Option<Vec<i32>>,
    pub priv_own_prizes: Option<Vec<i32>>,
    pub meta: OutMeta,
}

impl OutBuffers {
    pub fn new(
        widths: [u16; ArrayId::COUNT],
        n: usize,
        row_caps: [u32; 6],
        with_priv: bool,
    ) -> Self {
        let mut out = Self {
            n,
            records: vec![0; n * rec::WIDTH],
            active_slots: vec![0; n],
            acting_seats: vec![0; n],
            family_count: vec![0; n * Family::COUNT],
            i8s: Vec::new(),
            i16s: Vec::new(),
            i32s: Vec::new(),
            f16s: Vec::new(),
            f32s: Vec::new(),
            row_caps,
            widths,
            priv_opp_hand: with_priv.then(|| vec![0; n * PRIV_HAND_WIDTH]),
            priv_own_prizes: with_priv.then(|| vec![0; n * PRIV_PRIZE_WIDTH]),
            meta: OutMeta::default(),
        };
        for a in ArrayId::ALL {
            let len = n * row_caps[a.family() as usize] as usize * widths[a as usize] as usize;
            match a.dtype() {
                DType::I8 => out.i8s.push(vec![0; len]),
                DType::I16 => out.i16s.push(vec![0; len]),
                DType::I32 => out.i32s.push(vec![0; len]),
                DType::F16 => out.f16s.push(vec![0; len]),
                DType::F32 => out.f32s.push(vec![0.0; len]),
            }
        }
        out
    }

    /// Borrow as an `OutView`.
    pub fn view(&mut self) -> OutView<'_> {
        let mut i8s = self.i8s.iter_mut();
        let mut i16s = self.i16s.iter_mut();
        let mut i32s = self.i32s.iter_mut();
        let mut f16s = self.f16s.iter_mut();
        let mut f32s = self.f32s.iter_mut();
        let arrays = ArrayId::ALL
            .iter()
            .map(|a| match a.dtype() {
                DType::I8 => ArrayBuf::I8(i8s.next().expect("i8 array")),
                DType::I16 => ArrayBuf::I16(i16s.next().expect("i16 array")),
                DType::I32 => ArrayBuf::I32(i32s.next().expect("i32 array")),
                DType::F16 => ArrayBuf::F16(f16s.next().expect("f16 array")),
                DType::F32 => ArrayBuf::F32(f32s.next().expect("f32 array")),
            })
            .collect();
        OutView {
            records: &mut self.records,
            active_slots: &mut self.active_slots,
            acting_seats: &mut self.acting_seats,
            family_count: &mut self.family_count,
            arrays,
            row_caps: self.row_caps,
            priv_opp_hand: self.priv_opp_hand.as_deref_mut(),
            priv_own_prizes: self.priv_own_prizes.as_deref_mut(),
            meta: self.meta,
        }
    }

    /// Commit a view's returned metadata back into the owned buffers.
    pub fn take_meta(&mut self, meta: OutMeta) {
        self.meta = meta;
    }

    /// Typed read of one cell (as `f64`) for tests: `[b, row, col]` of `arr`.
    pub fn cell(&self, arr: ArrayId, b: usize, row: usize, col: usize) -> f64 {
        let w = self.widths[arr as usize] as usize;
        let cap = self.row_caps[arr.family() as usize] as usize;
        let idx = (b * cap + row) * w + col;
        let pos = ArrayId::ALL[..arr as usize]
            .iter()
            .filter(|x| x.dtype() == arr.dtype())
            .count();
        match arr.dtype() {
            DType::I8 => f64::from(self.i8s[pos][idx]),
            DType::I16 => f64::from(self.i16s[pos][idx]),
            DType::I32 => f64::from(self.i32s[pos][idx]),
            DType::F16 => f64::from(f16_bits_to_f32(self.f16s[pos][idx])),
            DType::F32 => f64::from(self.f32s[pos][idx]),
        }
    }

    /// Record row of group-local slot `local`.
    pub fn record(&self, local: usize) -> [i32; rec::WIDTH] {
        let mut r = [0; rec::WIDTH];
        r.copy_from_slice(&self.records[local * rec::WIDTH..(local + 1) * rec::WIDTH]);
        r
    }

    /// Layout-independent digest of batch row `b`: acting seat, family counts,
    /// and every array's first `count` rows (padding excluded). Identical
    /// decisions hash identically regardless of batch position or group split.
    pub fn row_digest(&self, b: usize) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        let mut eat = |v: i64| {
            for x in v.to_le_bytes() {
                h ^= u64::from(x);
                h = h.wrapping_mul(0x0000_0100_0000_01B3);
            }
        };
        eat(self.acting_seats[b]);
        let counts = &self.family_count[b * Family::COUNT..(b + 1) * Family::COUNT];
        for &c in counts {
            eat(i64::from(c));
        }
        let mut pos = [0usize; 5];
        for a in ArrayId::ALL {
            let dt = a.dtype() as usize;
            let k = pos[dt];
            pos[dt] += 1;
            let w = self.widths[a as usize] as usize;
            let cap = self.row_caps[a.family() as usize] as usize;
            let rows = counts[a.family() as usize] as usize;
            let range = b * cap * w..(b * cap + rows) * w;
            match a.dtype() {
                DType::I8 => self.i8s[k][range].iter().for_each(|&v| eat(i64::from(v))),
                DType::I16 => self.i16s[k][range].iter().for_each(|&v| eat(i64::from(v))),
                DType::I32 => self.i32s[k][range].iter().for_each(|&v| eat(i64::from(v))),
                DType::F16 => self.f16s[k][range].iter().for_each(|&v| eat(i64::from(v))),
                DType::F32 => self.f32s[k][range]
                    .iter()
                    .for_each(|&v| eat(i64::from(v.to_bits()))),
            }
        }
        if let (Some(ph), Some(pp)) = (&self.priv_opp_hand, &self.priv_own_prizes) {
            for &v in &ph[b * PRIV_HAND_WIDTH..(b + 1) * PRIV_HAND_WIDTH] {
                eat(i64::from(v));
            }
            for &v in &pp[b * PRIV_PRIZE_WIDTH..(b + 1) * PRIV_PRIZE_WIDTH] {
                eat(i64::from(v));
            }
        }
        h
    }

    /// Order-sensitive FNV-1a over every buffer byte (trace hashing).
    pub fn digest(&self) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        let mut eat = |bytes: &[u8]| {
            for &x in bytes {
                h ^= u64::from(x);
                h = h.wrapping_mul(0x0000_0100_0000_01B3);
            }
        };
        for v in &self.records {
            eat(&v.to_le_bytes());
        }
        for v in self.active_slots.iter().chain(&self.acting_seats) {
            eat(&v.to_le_bytes());
        }
        for v in &self.family_count {
            eat(&v.to_le_bytes());
        }
        for a in &self.i8s {
            for v in a {
                eat(&v.to_le_bytes());
            }
        }
        for a in &self.i16s {
            for v in a {
                eat(&v.to_le_bytes());
            }
        }
        for a in &self.i32s {
            for v in a {
                eat(&v.to_le_bytes());
            }
        }
        for a in &self.f16s {
            for v in a {
                eat(&v.to_le_bytes());
            }
        }
        for a in &self.f32s {
            for v in a {
                eat(&v.to_bits().to_le_bytes());
            }
        }
        for p in [&self.priv_opp_hand, &self.priv_own_prizes].into_iter().flatten() {
            for v in p {
                eat(&v.to_le_bytes());
            }
        }
        eat(&self.meta.active_count.to_le_bytes());
        eat(&self.meta.seq_len.to_le_bytes());
        h
    }
}

/// One slot's record (batch row assigned during assembly).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SlotRecord {
    pub live: i32,
    pub terminal: i32,
    pub winner: i32,
    pub select_player: i32,
    pub option_count: i32,
    pub select_min: i32,
    pub select_max: i32,
    pub turn: i32,
    pub decision_index: i32,
    pub prefix_len: i32,
    pub can_submit: i32,
    pub visible_count: i32,
    pub ordered: i32,
}

/// One active (decision-pending) slot to place in the batch.
pub(crate) struct ActiveEntry<'a> {
    pub local: usize,
    pub global: usize,
    pub seat: Seat,
    pub obs: &'a EncodedObs,
    pub priv_bags: Option<&'a ([i32; PRIV_HAND_WIDTH], [i32; PRIV_PRIZE_WIDTH])>,
}

/// Validate a view, compute `req_cap` / `seq_len`, write records, and (only if
/// every family fits) write the batch. Never truncates: on overflow the batch
/// arrays are untouched and `BufferTooSmall` carries `req_cap`.
pub(crate) fn assemble(
    schema: &ResolvedSchema,
    records: &[SlotRecord],
    active: &[ActiveEntry<'_>],
    out: &mut OutView<'_>,
) -> Result<OutMeta, EnvError> {
    let n = records.len();
    if out.records.len() < n * rec::WIDTH
        || out.active_slots.len() < n
        || out.acting_seats.len() < n
        || out.family_count.len() < n * Family::COUNT
        || out.arrays.len() != ArrayId::COUNT
    {
        return Err(EnvError::InvalidArg("out view smaller than group slot count"));
    }
    for (a, buf) in ArrayId::ALL.iter().zip(&out.arrays) {
        let need = n * out.row_caps[a.family() as usize] as usize * schema.width(*a);
        if buf.dtype() != a.dtype() || buf.len() < need {
            return Err(EnvError::InvalidArg("out array dtype or length mismatch"));
        }
    }
    let wants_priv = active.iter().any(|e| e.priv_bags.is_some());
    if wants_priv
        && (out.priv_opp_hand.as_ref().is_none_or(|p| p.len() < n * PRIV_HAND_WIDTH)
            || out.priv_own_prizes.as_ref().is_none_or(|p| p.len() < n * PRIV_PRIZE_WIDTH))
    {
        return Err(EnvError::InvalidArg("ctde priv_bags buffers missing or undersized"));
    }

    let mut req_cap = [0u32; 6];
    let mut max_seq = 0u32;
    for e in active {
        for (f, r) in req_cap.iter_mut().enumerate() {
            *r = (*r).max(e.obs.counts[f]);
        }
        max_seq = max_seq.max(e.obs.seq_rows());
    }
    let meta = OutMeta {
        active_count: active.len() as u32,
        seq_len: max_seq.div_ceil(16) * 16,
        req_cap,
        actual_cap: out.row_caps,
    };
    out.meta = meta;

    let mut batch_row = vec![-1i32; n];
    for (bi, e) in active.iter().enumerate() {
        batch_row[e.local] = bi as i32;
    }
    for (i, r) in records.iter().enumerate() {
        let row = &mut out.records[i * rec::WIDTH..(i + 1) * rec::WIDTH];
        row[rec::LIVE] = r.live;
        row[rec::TERMINAL] = r.terminal;
        row[rec::WINNER] = r.winner;
        row[rec::SELECT_PLAYER] = r.select_player;
        row[rec::OPTION_COUNT] = r.option_count;
        row[rec::SELECT_MIN] = r.select_min;
        row[rec::SELECT_MAX] = r.select_max;
        row[rec::BATCH_ROW] = batch_row[i];
        row[rec::TURN] = r.turn;
        row[rec::DECISION_INDEX] = r.decision_index;
        row[rec::PREFIX_LEN] = r.prefix_len;
        row[rec::CAN_SUBMIT] = r.can_submit;
        row[rec::VISIBLE_COUNT] = r.visible_count;
        row[rec::ORDERED] = r.ordered;
    }
    if (0..Family::COUNT).any(|f| req_cap[f] > out.row_caps[f]) {
        return Err(EnvError::BufferTooSmall { req_cap });
    }

    for (bi, e) in active.iter().enumerate() {
        out.active_slots[bi] = e.global as i64;
        out.acting_seats[bi] = e.seat as i64;
        for f in 0..Family::COUNT {
            out.family_count[bi * Family::COUNT + f] = e.obs.counts[f] as i32;
        }
        for (a, buf) in ArrayId::ALL.iter().zip(out.arrays.iter_mut()) {
            let cap = out.row_caps[a.family() as usize] as usize;
            let w = schema.width(*a);
            let base = bi * cap * w;
            buf.zero(base..base + cap * w);
            buf.copy_from(base, &e.obs.cells[*a as usize]);
        }
        if let Some((hand, prizes)) = e.priv_bags {
            let ph = out.priv_opp_hand.as_mut().expect("checked");
            ph[bi * PRIV_HAND_WIDTH..(bi + 1) * PRIV_HAND_WIDTH].copy_from_slice(hand);
            let pp = out.priv_own_prizes.as_mut().expect("checked");
            pp[bi * PRIV_PRIZE_WIDTH..(bi + 1) * PRIV_PRIZE_WIDTH].copy_from_slice(prizes);
        }
    }
    Ok(meta)
}

/// IEEE-754 binary32 -> binary16 bits with round-to-nearest-even.
pub fn f32_to_f16_bits(x: f32) -> u16 {
    let bits = x.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let mant = bits & 0x007F_FFFF;
    if exp == 0xFF {
        return sign | 0x7C00 | if mant != 0 { 0x0200 } else { 0 };
    }
    let e = exp - 127 + 15;
    if e >= 0x1F {
        return sign | 0x7C00;
    }
    if e <= 0 {
        if e < -10 {
            return sign;
        }
        let m = mant | 0x0080_0000;
        let shift = (14 - e) as u32;
        let half = 1u32 << (shift - 1);
        let rounded = m + half - 1 + ((m >> shift) & 1);
        return sign | (rounded >> shift) as u16;
    }
    let m = mant + 0x0000_0FFF + ((mant >> 13) & 1);
    if m & 0x0080_0000 != 0 {
        let e = e + 1;
        if e >= 0x1F {
            return sign | 0x7C00;
        }
        return sign | ((e as u16) << 10);
    }
    sign | ((e as u16) << 10) | ((m >> 13) as u16)
}

/// IEEE-754 binary16 bits -> binary32.
pub fn f16_bits_to_f32(h: u16) -> f32 {
    let sign = u32::from(h & 0x8000) << 16;
    let exp = u32::from((h >> 10) & 0x1F);
    let mant = u32::from(h & 0x03FF);
    let bits = match (exp, mant) {
        (0, 0) => sign,
        (0, _) => {
            // Subnormal: normalize.
            let mut e = 113u32;
            let mut m = mant;
            while m & 0x0400 == 0 {
                m <<= 1;
                e -= 1;
            }
            sign | (e << 23) | ((m & 0x03FF) << 13)
        }
        (0x1F, 0) => sign | 0x7F80_0000,
        (0x1F, _) => sign | 0x7FC0_0000,
        _ => sign | ((exp + 112) << 23) | (mant << 13),
    };
    f32::from_bits(bits)
}

/// Standalone observation packer (the same encoder the pools run on workers).
#[derive(Debug, Clone)]
pub struct ObsPacker {
    schema: ResolvedSchema,
    vocab: VocabRemap,
    mode: ObsMode,
    adapter: crate::adapter::ActionAdapter,
}

impl ObsPacker {
    pub fn new(
        schema: crate::schema::SchemaDescriptor,
        vocab: VocabRemap,
        n_defs: usize,
        mode: ObsMode,
        adapter: crate::adapter::ActionAdapter,
    ) -> Result<Self, EnvError> {
        Ok(Self {
            schema: ResolvedSchema::new(schema)?,
            vocab: vocab.validated(n_defs)?,
            mode,
            adapter,
        })
    }

    /// Encode the pending decision for `viewer` (normally `st.chooser()`). A
    /// non-chooser viewer gets an empty option map (it has no legal actions).
    #[allow(clippy::too_many_arguments)]
    pub fn encode_as(
        &self,
        st: &MatchState,
        spec: &MatchSpec,
        deck_ext_ids: &[i32; MAX_CARDS],
        viewer: Seat,
        adapter_state: crate::adapter::AdapterState,
        key: MaskKey,
        dec_idx: u32,
    ) -> (EncodedObs, ActionMap) {
        let map = if viewer == st.chooser() {
            self.adapter.build_map(adapter_state, &st.legal_actions(spec))
        } else {
            ActionMap::default()
        };
        let obs = encode_decision(
            &self.schema,
            &self.vocab,
            &self.mode,
            &DecisionView {
                st,
                spec,
                ext: deck_ext_ids,
                viewer,
                map: &map,
                key,
                dec_idx,
            },
        );
        (obs, map)
    }

    /// Assemble already-encoded decisions (`(local_slot, seat, obs)`) plus every
    /// slot record into `out` without truncation.
    pub fn assemble(
        &self,
        records: &[SlotRecord],
        active: &[(usize, Seat, &EncodedObs)],
        out: &mut OutView<'_>,
    ) -> Result<OutMeta, EnvError> {
        let entries: Vec<ActiveEntry<'_>> = active
            .iter()
            .map(|&(local, seat, obs)| ActiveEntry {
                local,
                global: local,
                seat,
                obs,
                priv_bags: None,
            })
            .collect();
        assemble(&self.schema, records, &entries, out)
    }

    /// Array widths of the resolved schema.
    pub fn widths(&self) -> [u16; ArrayId::COUNT] {
        self.schema.desc.array_widths
    }

    /// Placement `(array, col)` of a semantic field, if mapped.
    pub fn field(&self, f: crate::schema::SemanticField) -> Option<(ArrayId, usize)> {
        self.schema.lookup[f as usize].map(|(a, c, _)| (a, c as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f16_conversion_matches_reference_points() {
        assert_eq!(f32_to_f16_bits(1.0), 0x3C00);
        assert_eq!(f32_to_f16_bits(0.5), 0x3800);
        assert_eq!(f32_to_f16_bits(-2.0), 0xC000);
        assert_eq!(f32_to_f16_bits(65504.0), 0x7BFF);
        assert_eq!(f32_to_f16_bits(1.0e6), 0x7C00);
        assert_eq!(f32_to_f16_bits(0.0), 0);
        assert_eq!(f32_to_f16_bits(5.960_464_5e-8), 0x0001);
        for v in [0.0f32, 1.0, 0.25, 60.0, 130.0, 0.333, -7.5, 1234.0] {
            let back = f16_bits_to_f32(f32_to_f16_bits(v));
            assert!((back - v).abs() <= v.abs() * 1e-3 + 1e-7, "{v} -> {back}");
        }
    }

    #[test]
    fn live_mask_draws_are_keyed_deterministic_and_uniform_range() {
        let a = live_mask_draws(42, 1, 7);
        assert_eq!(a, live_mask_draws(42, 1, 7));
        assert_ne!(a, live_mask_draws(42, 0, 7));
        assert_ne!(a, live_mask_draws(42, 1, 8));
        assert_ne!(a, live_mask_draws(43, 1, 7));
        assert!(a.iter().all(|&x| (0.0..1.0).contains(&x)));
        // Golden pin: any change to the keyed mixer is a served-contract break.
        let golden = live_mask_draws(0x2026_1205, 1, 33);
        let pinned = golden.map(|x| (x * 4_294_967_296.0) as u32);
        assert_eq!(pinned, PINNED_DRAWS, "live-mask PRNG golden changed");
        // Rough uniformity over many keys.
        let mut mean = 0.0;
        for i in 0..4000u64 {
            mean += live_mask_draws(i, (i % 2) as u32, i * 3)[0];
        }
        mean /= 4000.0;
        assert!((mean - 0.5).abs() < 0.03, "mean {mean}");
    }

    const PINNED_DRAWS: [u32; 4] = [4_268_518_692, 2_725_774_243, 2_011_303_945, 1_023_662_510];
}
