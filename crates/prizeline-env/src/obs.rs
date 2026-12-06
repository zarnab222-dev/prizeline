//! Fused observation packing: redacted card identities -> family token rows ->
//! optional served live mask -> non-truncating batch assembly into caller views.
//!
//! Every row is derived from `MatchState::visible_card_refs` (redacted), public
//! header accessors, and the chooser's own legal actions, so permuting cards
//! hidden from the chooser cannot change a single output cell. `F1a` carries
//! anonymous hidden-zone counts (`card_id = 0`), plus under the served snapshot
//! belief the viewer's own looked-at cards a top-deck look returns to the deck.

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

/// F5 row of the SELECTION token.
const SELECTION_ROW: usize = 3;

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

/// Served live-mask parameters (served-repaired contract of the trainer's mask).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveMaskConfig {
    /// Enabled `StaticZeroGroup::mask_flag` bits.
    pub mask_flags: u8,
    pub snapshot_belief: bool,
    pub selection_context: bool,
    /// Zero `RemainDamageCounter` (and its validity) unless the prompt is a
    /// damage-counter allocation with counters still to place.
    pub damage_budget: bool,
    /// Draw-0 thresholds `(num, den)`: keep the effect id on a text prompt
    /// (`draw < p0`, effect present), hide a text prompt's context
    /// (`draw >= p1`, or whenever the effect is kept), and drop an action
    /// prompt's context (`draw < p2`).
    pub text_context_masks: [(u32, u32); 3],
    /// Unknown-opponent-id rate: draw 2 gates at `rate / 0.79`, draw 3 picks
    /// which eligible opponent discard id becomes unknown. Draw 1 is reserved
    /// (the reference transform does not consume it either).
    pub unknown_opponent_rate: (u32, u32),
    /// Emit zero `F3` rows. Off by default: the reference transform keeps every
    /// body-attack row and only zeroes its cost-met column (a static-zero group).
    pub drop_f3: bool,
}

impl Default for LiveMaskConfig {
    fn default() -> Self {
        Self {
            mask_flags: crate::schema::mask_flags::ALL,
            snapshot_belief: true,
            selection_context: true,
            damage_budget: true,
            text_context_masks: [(3, 23), (12, 23), (20, 817)],
            unknown_opponent_rate: (79, 1659),
            drop_f3: false,
        }
    }
}

/// Keyed live-mask PRNG multipliers for `(seed, seat, dec_idx)`.
pub const LIVE_MASK_PRIMES: [u32; 3] = [0x9E37_79B1, 0x85EB_CA77, 0xC2B2_AE3D];
/// Per-draw salts.
pub const LIVE_MASK_SALTS: [u32; 4] = [0x27D4_EB2D, 0x1656_67B1, 0x6C8E_9CF5, 0x517C_C1B7];

/// Four uniform draws in `[0, 1)` keyed purely by `(seed, seat, dec_idx)`.
/// Bit-identical to the trainer's reference twin, which mixes in wrapping
/// 64-bit arithmetic and masks to 32 bits: only the low 32 bits of each key
/// reach the result, so 32-bit wrapping arithmetic reproduces it exactly.
pub fn live_mask_draws(seed: u64, seat: u32, dec_idx: u64) -> [f64; 4] {
    let [p1, p2, p3] = LIVE_MASK_PRIMES;
    let base = (seed as u32).wrapping_mul(p1) ^ seat.wrapping_mul(p2) ^ (dec_idx as u32).wrapping_mul(p3);
    LIVE_MASK_SALTS.map(|salt| {
        let mut x = base ^ salt;
        x = ((x >> 16) ^ x).wrapping_mul(0x045D_9F3B);
        x = ((x >> 16) ^ x).wrapping_mul(0x045D_9F3B);
        x ^= x >> 16;
        f64::from(x) / 4_294_967_296.0
    })
}

fn ratio((n, den): (u32, u32)) -> f64 {
    f64::from(n) / f64::from(den.max(1))
}

/// SELECTION-token fields the served selection-context transform rewrites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SelectionFields {
    pub select_type: i32,
    pub context: i32,
    /// External id of the effect source (`SelectEffectExtId`).
    pub effect: i32,
    /// External id of the card the prompt is about (`SelectContextCard`). The
    /// native encoder never emits one (`0`, invalid); the served transform
    /// derives it from the effect source.
    pub card: i32,
    pub valid_type: bool,
    pub valid_context: bool,
    pub valid_effect: bool,
    pub valid_card: bool,
    pub remain_damage: i32,
    pub valid_remain_damage: bool,
}

/// Option-level facts the selection transform reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SelectionInputs {
    /// Some live option targets the prize area.
    pub has_prize_option: bool,
    /// Some live option has the attach type.
    pub has_attach_option: bool,
    /// External id of the viewer's own Active (`0` when hidden or empty).
    pub own_active_ext: i32,
}

/// Served selection-context + damage-budget transform on one SELECTION token,
/// keyed on draw 0. Classifies the prompt from its unmasked type/context:
/// setup, prize, text (`text_prompt_types`), damage allocation, otherwise entity;
/// type `0` is an action prompt.
pub fn served_selection_mask(
    cfg: &LiveMaskConfig,
    desc: &crate::schema::SchemaDescriptor,
    draw0: f64,
    inp: &SelectionInputs,
    f: &mut SelectionFields,
) {
    let sc = desc.selection_contexts;
    let ov = desc.overrides;
    let is_ov = |id: i32, ov_id: i32| ov_id >= 0 && id != 0 && id == ov_id;
    let (types, ctx, effect) = (f.select_type, f.context, f.effect);
    let prompt = types != 0;
    let prize = prompt && inp.has_prize_option;
    let setup = prompt && (ctx == sc.setup.0 || ctx == sc.setup.1);
    let is_text = desc.text_prompt_types.contains(&types);
    let alloc_ctx = ctx == sc.damage_counter.0 || ctx == sc.damage_counter.1;
    let entity = prompt && !setup && !prize && !is_text && !alloc_ctx;
    let allocation = prompt && alloc_ctx;
    if cfg.damage_budget && !(allocation && f.remain_damage > 0) {
        f.remain_damage = 0;
        f.valid_remain_damage = false;
    }
    if !cfg.selection_context {
        return;
    }
    let text = prompt && is_text;
    let act = !prompt;
    if setup {
        f.select_type = 0;
    }
    let fetch_attach = |id: i32| is_ov(id, ov.energy_fetch_attach_ext_id) && ctx == sc.attach_target;
    if cfg.snapshot_belief && entity && fetch_attach(effect) && inp.has_attach_option {
        f.select_type = 0;
        f.valid_type = false;
    }
    let switch = entity && ctx == sc.switch;
    let promotion = switch || (entity && ctx == sc.promotion);
    // Origin: the effect source, else the context card, else (switch) the own Active.
    let origin = if effect != 0 { effect } else { f.card };
    let origin = if switch && origin == 0 { inp.own_active_ext } else { origin };
    let card_only = entity
        && (promotion || is_ov(origin, ov.card_only_reparent_ext_id) || fetch_attach(origin));
    if switch {
        f.context = sc.promotion;
        f.valid_context = true;
    }
    // Entity prompts name their origin as both context card and effect; any other
    // prompt without a context card borrows the effect source.
    if entity {
        f.card = origin;
        f.effect = origin;
        f.valid_effect = origin != 0;
    } else if prompt && f.card == 0 {
        f.card = effect;
    }
    if prompt {
        f.valid_card = f.card != 0;
    }
    let [pair_p, hide_p, act_p] = cfg.text_context_masks.map(ratio);
    let pair = f.effect != 0 && draw0 < pair_p;
    let hide_text_context = pair || draw0 >= hide_p;
    let drop_card = act || prize || (text && !pair);
    // A card-only prompt keeps its context card and loses only the effect id.
    if drop_card || setup {
        f.card = 0;
        f.valid_card = false;
    }
    if drop_card || card_only || setup {
        f.effect = 0;
        f.valid_effect = false;
    }
    let drop_purpose = prize
        || (entity && !promotion)
        || (text && hide_text_context)
        || (act && draw0 < act_p)
        || setup;
    if drop_purpose {
        f.context = 0;
        f.valid_context = false;
    }
}

/// Served unknown-opponent-id pick: index into the eligible opponent discard
/// rows (in row order) whose id becomes unknown, or `None`.
pub fn served_unknown_pick(rate: (u32, u32), draw2: f64, draw3: f64, eligible: usize) -> Option<usize> {
    let gate = ratio(rate) / 0.79;
    (rate.0 > 0 && eligible > 0 && draw2 < gate)
        .then(|| ((draw3 * eligible as f64) as usize).min(eligible - 1))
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
    /// Sequence rows of the native layout this decision was derived from. The
    /// served mask can only shrink it (dropped hidden buckets).
    pub native_seq_rows: u32,
    /// Indexed by `ArrayId`.
    pub cells: Vec<Cells>,
}

impl EncodedObs {
    /// Sequence length contribution: the emitted `F5 + F2 + F1a + F1b + F4`
    /// rows, never below the native layout's. The reference mask runs on a
    /// batch already padded for the native rows and does not shrink it.
    pub fn seq_rows(&self) -> u32 {
        self.counts[..5].iter().sum::<u32>().max(self.native_seq_rows)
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
    HeldSearchChoice,
    KnownPrize,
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

    fn get_i32(&self, arr: ArrayId, row: usize, col: usize) -> i32 {
        let idx = row * self.schema.width(arr) + col;
        match &self.cells[arr as usize] {
            Cells::Int(c) => c[idx],
            Cells::Float(c) => c[idx] as i32,
        }
    }

    fn read_field(&self, row: usize, field: S, cur: (i32, bool)) -> (i32, bool) {
        if let Some((arr, col, valid)) = self.schema.lookup[field as usize] {
            let v = self.get_i32(arr, row, col as usize);
            let ok = valid.map_or(cur.1, |(va, vc)| self.get_i32(va, row, vc as usize) != 0);
            (v, ok)
        } else {
            cur
        }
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

    /// Overwrite a field and its validity bit: an invalid field reads zero.
    fn assign(&mut self, row: usize, field: S, v: f64, is_valid: bool) {
        if let Some((arr, col, valid)) = self.schema.lookup[field as usize] {
            self.put(arr, row, col as usize, if is_valid { v } else { 0.0 });
            if let Some((varr, vcol)) = valid {
                self.put(varr, row, vcol as usize, b(is_valid));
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
    /// `(zone, owner, count)` of the five anonymous hidden-zone buckets.
    hidden: [(i32, i32, u8); 5],
    /// Viewer-known top-of-deck cards, named and excluded from the deck buckets.
    known_top: Vec<KnownTop>,
    code: PromptCode,
    effect_ext: i32,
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

    // ---- Prompt code and effect source (pre-mask).
    let prompt = st.prompt_kind();
    let code: PromptCode = if dv.map.retreat_sub_prompt {
        d.retreat_bench_prompt
    } else {
        d.prompt_codes[prompt as usize]
    };
    let effect_ext = vis.prompt_effect_source.map_or(0, |r| r.ext_id);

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
    let look_owner = vis.revealed_deck_owner.map_or(0, rel);
    push_all(&vis.own_revealed, CardSrc::OwnLooking, z.looking, look_owner, None);
    push_all(
        &vis.group_selection,
        CardSrc::HeldSearchChoice,
        z.looking,
        rel(st.chooser()),
        None,
    );
    for card in [vis.own_selected_search_card, vis.own_guess_card]
        .into_iter()
        .flatten()
    {
        push_all(&[card], CardSrc::HeldSearchChoice, z.looking, 0, None);
    }
    for seat in [viewer, viewer.opponent()] {
        for (_, _, group) in &vis.known_prize_groups[seat as usize] {
            push_all(group, CardSrc::KnownPrize, z.prizes, rel(seat), None);
        }
        for &(_, card) in &vis.known_prizes[seat as usize] {
            push_all(&[card], CardSrc::KnownPrize, z.prizes, rel(seat), None);
        }
    }
    push_all(&vis.opp_revealed_hand, CardSrc::OppHand, z.hand, 1, None);
    if let Some((r, owner)) = vis.stadium {
        push_all(&[r], CardSrc::Stadium, z.stadium, rel(owner), None);
        if let Some(partner) = vis.stadium_partner {
            push_all(&[partner], CardSrc::Stadium, z.stadium, rel(owner), None);
        }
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

    // ---- F1a anonymous hidden-zone counts (cards already emitted elsewhere excluded).
    let opp_hand_anon = vis.opp_hand_len.saturating_sub(vis.opp_revealed_hand.len() as u8);
    let known_prize_count = |seat: Seat| {
        let i = seat as usize;
        (vis.known_prizes[i].len() + vis.known_prize_groups[i].iter().map(|g| g.2.len()).sum::<usize>()) as u8
    };
    let hidden = [
        (z.deck, 0, vis.own_deck_len.saturating_sub(vis.own_deck_known_top.len() as u8)),
        (z.prizes, 0, vis.own_prizes_len - known_prize_count(viewer)),
        (z.hand, 1, opp_hand_anon),
        (z.deck, 1, vis.opp_deck_len.saturating_sub(vis.opp_deck_known_top.len() as u8)),
        (z.prizes, 1, vis.opp_prizes_len - known_prize_count(viewer.opponent())),
    ];
    let pending_len = vis.own_pending_top.len();
    let known_top: Vec<KnownTop> = vis
        .own_pending_top
        .iter()
        .enumerate()
        .map(|(i, r)| KnownTop {
            ext_id: r.ext_id,
            owner: 0,
            position: (i + 1).min(usize::from(u8::MAX)) as u8,
        })
        .chain(
            [(&vis.own_deck_known_top, 0i32), (&vis.opp_deck_known_top, 1i32)]
                .into_iter()
                .flat_map(|(top, owner)| {
                    let offset = if owner == 0 { pending_len } else { 0 };
                    top.iter().enumerate().map(move |(i, r)| KnownTop {
                        ext_id: r.ext_id,
                        owner,
                        position: (offset + i + 1).min(usize::from(u8::MAX)) as u8,
                    })
                }),
        )
        .collect();
    // ---- F4 options.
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
    let host_slot = st.prompt_selected_host_slot(dv.spec).map(usize::from);
    let host_payment = st.prompt_remaining_energy_units(dv.spec).is_some();
    let fixed_destination = st.prompt_context(dv.spec)
        .filter(|_| host_payment)
        .and_then(|[_, _, dst]| body_ref(usize::from(dst)));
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
                Action::UseAbility { slot } if slot == prizeline_core::NONE_U8 => F4Row {
                    ty: t.ability,
                    area: a.stadium,
                    src: card_ref(&|c| c.src == CardSrc::Stadium),
                    ..F4Row::default()
                },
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
                    let attack_id = st.attack_sources(dv.spec, own_act).nth(usize::from(attack_idx / 2))
                        .map_or(0, |card| vocab.attack_id(dv.ext[card.0 as usize], dv.spec.def_id_of(card), usize::from(attack_idx % 2)));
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
                Action::ResolveTrigger{slot,def_id,subject_slot} => F4Row{
                    ty:t.card,
                    src:card_ref(&|c| c.r.def_id==def_id && matches!(c.src,CardSrc::Energy(s)|CardSrc::Tool(s) if s==usize::from(slot))).or_else(||body_ref(usize::from(slot))),
                    tgt:(subject_slot!=u8::MAX).then(||body_ref(usize::from(subject_slot))).flatten(),
                    ..F4Row::default()
                },
                Action::ResolveEndEffect {slot,def_id,discard} => F4Row {
                    ty: if discard {t.energy_card} else {t.card}, tgt:body_ref(slot as usize),
                    src: card_ref(&|c| c.r.def_id == def_id && matches!(c.src,CardSrc::Energy(s) | CardSrc::Tool(s) if s == usize::from(slot))).or_else(|| body_ref(slot as usize)),
                    ..F4Row::default()
                },
                Action::Mulligan => F4Row { ty: t.no, ..F4Row::default() },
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
                    let own = |s: CardSrc| {
                        matches!(s, CardSrc::Energy(slot)
                            if prizeline_core::state::slot_owner(slot) == viewer)
                    };
                    // Removal prompts bind to the engine's publicly selected host body.
                    let on_host = |s: CardSrc| {
                        matches!((s, host_slot), (CardSrc::Energy(x) | CardSrc::Tool(x), Some(h)) if x == h)
                    };
                    let looking = |s: CardSrc| s == CardSrc::OwnLooking;
                    let preds: &[&dyn Fn(CardSrc) -> bool] = match prompt {
                        PromptKind::ChooseDeckSearchCard | PromptKind::ChooseTopDeckKeep => {
                            &[&looking]
                        }
                        PromptKind::VmChooseCardDef if host_payment => &[&on_host],
                        PromptKind::ChooseRetreatEnergy | PromptKind::ChooseOpponentEnergyCard => {
                            &[&on_host]
                        }
                        _ => &[
                            &on_host,
                            &looking,
                            &|s| s == CardSrc::OwnHand,
                            &|s| s == CardSrc::OwnDiscard,
                            &own,
                            &|s| matches!(s, CardSrc::Energy(_) | CardSrc::Tool(_)),
                            &|s| s == CardSrc::OppDiscard,
                            &|s| s == CardSrc::OppHand,
                        ],
                    };
                    let src = preds
                        .iter()
                        .find_map(|p| card_ref(&|c| c.r.def_id == def_id && p(c.src)));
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
                        tgt: fixed_destination,
                        ..F4Row::default()
                    }
                }
                Action::ChooseCount { count } if prompt == PromptKind::VmConfirmTrigger => F4Row {
                    ty: if count == 0 { t.no } else { t.yes },
                    ..F4Row::default()
                },
                Action::GuessHp { hp } => F4Row {
                    ty: t.number,
                    number: Some(i32::from(hp)),
                    ..F4Row::default()
                },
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

    OptionRows {
        bodies,
        cards,
        hidden,
        known_top,
        code,
        effect_ext,
        f4,
        slot_row,
    }
}

/// A viewer-known card at `position` (1 = top) of a deck, in viewer-relative `owner` terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct KnownTop {
    ext_id: i32,
    owner: i32,
    position: u8,
}

/// One emitted F1a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct HiddenRow {
    zone: i32,
    owner: i32,
    count: i32,
    ext_id: i32,
    /// Native bucket index of an anonymous count row (`None`: a named card).
    bucket: Option<usize>,
    evidence: bool,
    /// Known deck position (1 = top), `0` when not positioned.
    deck_pos: u8,
}

impl HiddenRow {
    fn known_top(k: &KnownTop, deck_zone: i32) -> Self {
        Self {
            zone: deck_zone,
            owner: k.owner,
            count: 1,
            ext_id: k.ext_id,
            bucket: None,
            evidence: true,
            deck_pos: k.position,
        }
    }
}

/// Emitted F1a / F1b rows plus the native-row -> emitted-row maps that every
/// row reference is rebased through.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RowPlan {
    hidden: Vec<HiddenRow>,
    /// Emitted F1b rows, as native card-row indices.
    seen: Vec<usize>,
    /// Emitted F1a index of each native bucket. A dropped bucket resolves to
    /// the last kept row before it, or `-1` (the row preceding F1a) if none.
    hidden_at: [i64; 5],
    /// Emitted `(family, index)` of each native card row.
    seen_at: Vec<(Family, usize)>,
}

impl RowPlan {
    /// Absolute token row of a native row reference, given the emitted
    /// per-family row offsets.
    fn token_row(&self, offset: &[i64; 6], r: RowRef) -> i64 {
        match r.fam {
            Family::F1a => offset[Family::F1a as usize] + self.hidden_at[r.idx],
            Family::F1b => {
                let (fam, idx) = self.seen_at[r.idx];
                offset[fam as usize] + idx as i64
            }
            fam => offset[fam as usize] + r.idx as i64,
        }
    }

    /// Native layout: all five buckets, then the named known deck tops in order, every
    /// card row, identity maps.
    fn native(hidden: &[(i32, i32, u8); 5], known: &[KnownTop], deck_zone: i32, n_cards: usize) -> Self {
        Self {
            hidden: hidden
                .iter()
                .enumerate()
                .map(|(i, &(zone, owner, count))| HiddenRow {
                    zone,
                    owner,
                    count: i32::from(count),
                    ext_id: 0,
                    bucket: Some(i),
                    evidence: false,
                    deck_pos: 0,
                })
                .chain(known.iter().map(|k| HiddenRow::known_top(k, deck_zone)))
                .collect(),
            seen: (0..n_cards).collect(),
            hidden_at: [0, 1, 2, 3, 4],
            seen_at: (0..n_cards).map(|i| (Family::F1b, i)).collect(),
        }
    }

    /// Served snapshot-belief layout over the native rows: empty buckets are
    /// dropped and the survivors become evidence-backed anonymous counts. On a
    /// top-deck look (`to_deck[i]` marks the viewer's own looking rows) those
    /// cards leave F1b and follow the buckets as named own-deck rows.
    fn snapshot(
        hidden: &[(i32, i32, u8); 5],
        known: &[KnownTop],
        card_ext: &[i32],
        to_deck: &[bool],
        deck_zone: i32,
    ) -> Self {
        let mut plan = Self {
            hidden: Vec::with_capacity(hidden.len() + card_ext.len()),
            seen: Vec::with_capacity(card_ext.len()),
            hidden_at: [-1; 5],
            seen_at: Vec::with_capacity(card_ext.len()),
        };
        for (i, &(zone, owner, count)) in hidden.iter().enumerate() {
            if count > 0 {
                plan.hidden.push(HiddenRow {
                    zone,
                    owner,
                    count: i32::from(count),
                    ext_id: 0,
                    bucket: Some(i),
                    evidence: true,
                    deck_pos: 0,
                });
            }
            plan.hidden_at[i] = plan.hidden.len() as i64 - 1;
        }
        plan.hidden.extend(known.iter().map(|k| HiddenRow::known_top(k, deck_zone)));
        for (i, (&ext_id, &named)) in card_ext.iter().zip(to_deck).enumerate() {
            if named {
                plan.seen_at.push((Family::F1a, plan.hidden.len()));
                plan.hidden.push(HiddenRow {
                    zone: deck_zone,
                    owner: 0,
                    count: 1,
                    ext_id,
                    bucket: None,
                    evidence: true,
                    deck_pos: 0,
                });
            } else {
                plan.seen_at.push((Family::F1b, plan.seen.len()));
                plan.seen.push(i);
            }
        }
        plan
    }
}

/// Served snapshot belief over one decision's native rows. A top-deck look of
/// the recon directive (some option offers one of the viewer's own looking
/// cards) returns those cards to the deck: their options move to the deck area
/// and the rows become named own-deck cards. The reference also adjusts two
/// numeric cells this schema names no field for (the selection's looking count
/// and the turn state's own-deck size); those stay native.
fn snapshot_plan(
    d: &crate::SchemaDescriptor,
    code: PromptCode,
    effect_ext: i32,
    hidden: &[(i32, i32, u8); 5],
    known: &[KnownTop],
    cards: &[CardRow],
    f4: &mut [F4Row],
) -> RowPlan {
    let own_looking = |c: &CardRow| c.zone == d.zone_codes.looking && c.owner == 0;
    let offered = |r: &RowRef| r.fam == Family::F1b && own_looking(&cards[r.idx]);
    let recon_ov = d.overrides.recon_directive_ext_id;
    let top_look = code.context == d.selection_contexts.recon_context
        && recon_ov >= 0
        && effect_ext != 0
        && effect_ext == recon_ov
        && f4.iter().any(|r| r.src.iter().chain(&r.tgt).any(offered));
    if top_look {
        for r in f4.iter_mut() {
            if r.src.as_ref().is_some_and(offered) {
                r.area = d.area_codes.deck;
            }
        }
    }
    let card_ext: Vec<i32> = cards.iter().map(|c| c.r.ext_id).collect();
    let to_deck: Vec<bool> = cards.iter().map(|c| top_look && own_looking(c)).collect();
    RowPlan::snapshot(hidden, known, &card_ext, &to_deck, d.zone_codes.deck)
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

    let OptionRows {
        bodies,
        cards,
        hidden,
        known_top,
        code,
        effect_ext,
        mut f4,
        slot_row,
    } = option_rows(d, vocab, dv, &vis);
    let z = d.zone_codes;
    let a = d.area_codes;
    let t = d.f4_types;
    let own_act = active_slot(viewer);
    let body_ref = |slot| board_row(&slot_row, slot);

    let plan = if masked.is_some_and(|m| m.snapshot_belief) {
        snapshot_plan(d, code, effect_ext, &hidden, &known_top, &cards, &mut f4)
    } else {
        RowPlan::native(&hidden, &known_top, d.zone_codes.deck, cards.len())
    };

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
            if body.root.is_none() { continue; }
            let pool = st.attached_energy_pool(spec, slot);
            for (depth, source) in st.attack_sources(spec, slot).enumerate() {
                let def_id = spec.def_id_of(source);
                for (idx, atk) in spec.def(def_id).attacks.iter().enumerate() {
                    if let Some(atk) = atk {
                        f3.push(AtkRow {
                            body: i,
                            ordinal: 2 * depth + idx,
                            id: vocab.attack_id(dv.ext[source.0 as usize], def_id, idx),
                            cost_met: st.attack_cost_met(spec,slot,2 * depth + idx,atk.cost,&pool),
                        });
                    }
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
        plan.hidden.len() as u32,
        plan.seen.len() as u32,
        f4.len() as u32,
        f3.len() as u32,
    ];
    let mut offset = [0i64; 6];
    let mut acc = 0i64;
    for fam in d.token_family_order {
        offset[fam as usize] = acc;
        acc += i64::from(counts[fam as usize]);
    }
    let abs = |r: Option<RowRef>| r.map_or(-1.0, |r| plan.token_row(&offset, r) as f64);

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
        // Effective HP: printed HP plus Tool / Stadium modifiers in play.
        let max_hp = f64::from(st.effective_hp(spec, slot));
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
        for (k, field) in fields.into_iter().enumerate() {
            w.set(i, field, f64::from(pool[k]));
        }
        // Total includes the trailing any-element (wildcard) entry.
        let total: f64 = pool.iter().map(|&u| f64::from(u)).sum();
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
    for (i, h) in plan.hidden.iter().enumerate() {
        w.set(i, S::F1aCardId, f64::from(h.ext_id));
        w.set(i, S::F1aParentRow, -1.0);
        w.set(i, S::F1aZone, f64::from(h.zone));
        w.set(i, S::F1aOwner, f64::from(h.owner));
        w.set(i, S::F1aMultiplicity, f64::from(h.count));
        w.set(i, S::F1aEvidenceBacked, b(h.evidence));
        w.set(i, S::F1aDeckPosition, f64::from(h.deck_pos));
        // Segment fields describe the native bucket; a named card has none.
        if let Some(bucket) = h.bucket {
            w.set(i, S::F1aSegmentPos, bucket as f64);
            w.set(i, S::F1aSegmentSize, f64::from(h.count));
        }
    }

    // F1b.
    // Unknown-id eligibility: live opponent discard-zone rows with a known id.
    let mut opp_discard_rows: Vec<usize> = Vec::new();
    for (i, c) in plan.seen.iter().map(|&k| &cards[k]).enumerate() {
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
        for (e, field) in crate::schema::ENERGY_PROVIDES_FIELDS.into_iter().enumerate() {
            w.set(i, field, b(meta.energy_provides & (1 << e) != 0));
        }
        w.set(i, S::F1bIsAceSpec, b(meta.ace_spec));
        w.set(i, S::F1bEnergyUnits, f64::from(meta.energy_amount));
        if c.zone == z.discard && c.owner == 1 && c.r.ext_id != 0 {
            opp_discard_rows.push(i);
        }
    }

    // F4.
    let allocation = st.pending_damage_allocation(spec);
    let eligible = d.f4_eligible_col as usize;
    for (i, r) in f4.iter().enumerate() {
        w.set(i, S::F4AttackId, f64::from(r.attack_id));
        w.set(i, S::F4SrcRow, abs(r.src));
        w.set(i, S::F4TgtRow, abs(r.tgt));
        w.set(i, S::F4Type, f64::from(r.ty));
        w.set(i, S::F4Area, f64::from(r.area));
        let selected = allocation.and_then(|(counts, _)| {
            let src = r.src.filter(|src| src.fam == Family::F2)?;
            let slot = bodies[src.idx].0;
            let local = slot.checked_sub(active_slot(st.allocation_owner(spec)?))?;
            counts.get(local).copied()
        });
        w.set(i, S::F4MaskCount, b(selected.is_some()));
        w.set(i, S::F4MaskNumber, b(r.number.is_some()));
        w.set(i, S::F4MaskOrdinal, b(r.ordinal.is_some()));
        w.set(i, S::F4Selected, b(selected.is_some_and(|n| n > 0)));
        w.set(i, S::F4Count, f64::from(selected.unwrap_or(1)));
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
    let remain = st.prompt_remaining_damage_counters(spec);
    let sel = SelectionFields {
        select_type: code.select_type,
        context: code.context,
        effect: effect_ext,
        card: 0,
        valid_type: true,
        valid_context: true,
        valid_effect: effect_ext != 0,
        valid_card: false,
        remain_damage: remain.map_or(0, i32::from),
        valid_remain_damage: remain.is_some(),
    };
    let flags = st.seat_flags(viewer);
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
    let r = SELECTION_ROW;
    for (field, v, valid) in [
        (S::SelectType, sel.select_type, sel.valid_type),
        (S::SelectContext, sel.context, sel.valid_context),
        (S::SelectEffectExtId, sel.effect, sel.valid_effect),
        (S::RemainDamageCounter, sel.remain_damage, sel.valid_remain_damage),
    ] {
        // Invalid fields stay zero with a zero validity bit.
        if valid {
            w.set(r, field, f64::from(v));
        }
    }
    w.set(r, S::SelectMin, b(!dv.map.can_submit()));
    w.set(r, S::SelectMax, 1.0);
    w.set(r, S::SelectOptionCount, dv.map.option_count() as f64);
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
            vis.own_deck_len,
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
    if let Some(units) = st.prompt_remaining_energy_units(spec) {
        w.set(r, S::PromptRemainingEnergyUnits, f64::from(units));
    }
    if let Some((kind, src, dst)) = st.pending_hit(spec) {
        w.set(r, S::PromptHitCoin, f64::from(kind as u8));
        w.set(r, S::PromptSrcSlot, abs(body_ref(usize::from(src))));
        w.set(r, S::PromptDstSlot, abs(body_ref(usize::from(dst))));
    }
    if let Some(rounds) = vis.group_rounds_left {
        w.set(r, S::PromptSealedRounds, f64::from(rounds));
    }
    if let Some(species) = st.announced_species(spec) {
        w.set(r, S::PromptAnnouncedSpecies, f64::from(species));
    }
    if let Some(cards) = st.prompt_remaining_energy_cards(spec) {
        w.set(r, S::PromptRemainingEnergyCards, f64::from(cards));
    }
    if let Some([stage, src, dst]) = st.prompt_context(spec) {
        w.set(r, S::PromptSubstage, f64::from(stage));
        if src != prizeline_core::NONE_U8 {
            w.set(r, S::PromptSrcSlot, abs(body_ref(src as usize)));
        }
        if dst != prizeline_core::NONE_U8 {
            w.set(r, S::PromptDstSlot, abs(body_ref(dst as usize)));
        }
    }

    // ---- Served live mask, in the reference transform's order: static zeroes,
    // then the selection rewrite, then the unknown-opponent-id pick.
    if let Some(m) = masked {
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
        let inputs = SelectionInputs {
            has_prize_option: f4.iter().any(|r| r.area == a.prize),
            has_attach_option: f4.iter().any(|r| r.ty == t.attach),
            own_active_ext: vis.board[own_act]
                .as_ref()
                .and_then(|b| b.root)
                .map_or(0, |r| r.ext_id),
        };
        let mut sel = sel;
        (sel.select_type, sel.valid_type) =
            w.read_field(SELECTION_ROW, S::SelectType, (sel.select_type, sel.valid_type));
        (sel.context, sel.valid_context) =
            w.read_field(SELECTION_ROW, S::SelectContext, (sel.context, sel.valid_context));
        (sel.card, sel.valid_card) =
            w.read_field(SELECTION_ROW, S::SelectContextCard, (sel.card, sel.valid_card));
        (sel.effect, sel.valid_effect) =
            w.read_field(SELECTION_ROW, S::SelectEffectExtId, (sel.effect, sel.valid_effect));
        (sel.remain_damage, sel.valid_remain_damage) = w.read_field(
            SELECTION_ROW,
            S::RemainDamageCounter,
            (sel.remain_damage, sel.valid_remain_damage),
        );
        served_selection_mask(&m, d, draws[0], &inputs, &mut sel);
        for (field, v, valid) in [
            (S::SelectType, sel.select_type, sel.valid_type),
            (S::SelectContext, sel.context, sel.valid_context),
            (S::SelectContextCard, sel.card, sel.valid_card),
            (S::SelectEffectExtId, sel.effect, sel.valid_effect),
            (S::RemainDamageCounter, sel.remain_damage, sel.valid_remain_damage),
        ] {
            w.assign(SELECTION_ROW, field, f64::from(v), valid);
        }
        if let Some(k) =
            served_unknown_pick(m.unknown_opponent_rate, draws[2], draws[3], opp_discard_rows.len())
        {
            w.set(opp_discard_rows[k], S::F1bCardId, 0.0);
        }
    }

    EncodedObs {
        counts,
        native_seq_rows: (f5_tokens.len() + bodies.len() + hidden.len() + known_top.len() + cards.len() + f4.len())
            as u32,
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
        seq_len: max_seq.div_ceil(16).saturating_mul(16),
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
        let mut mean = 0.0;
        for i in 0..4000u64 {
            mean += live_mask_draws(i, (i % 2) as u32, i * 3)[0];
        }
        mean /= 4000.0;
        assert!((mean - 0.5).abs() < 0.03, "mean {mean}");
    }

    /// Reference vectors produced by the trainer's host draw twin (`x * 2^32`).
    #[test]
    fn live_mask_draws_match_reference_twin() {
        let cases: [((u64, u32, u64), [u32; 4]); 6] = [
            ((0x2026_1205, 1, 33), [546_432_890, 1_397_873_722, 1_368_774_311, 3_709_915_998]),
            ((0, 0, 0), [651_919_620, 4_021_617_421, 905_199_091, 2_662_005_443]),
            ((42, 1, 7), [763_362_523, 1_556_037_416, 2_022_596_029, 1_400_706_218]),
            ((123_456_789_012_345, 0, 999), [4_261_424_999, 830_596_225, 4_069_918_889, 1_435_781_356]),
            ((u64::MAX, 1, (1 << 40) + 5), [875_371_556, 2_593_292_470, 1_320_149_084, 2_298_754_342]),
            ((7, 1, 1), [1_086_939_529, 57_295_409, 2_379_112_551, 4_135_781_302]),
        ];
        for ((seed, seat, dec), want) in cases {
            let got = live_mask_draws(seed, seat, dec).map(|x| (x * 4_294_967_296.0) as u32);
            assert_eq!(got, want, "key ({seed}, {seat}, {dec})");
        }
    }

    struct Fnv(u64);
    impl Fnv {
        fn eat(&mut self, v: i64) {
            for x in v.to_le_bytes() {
                self.0 ^= u64::from(x);
                self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
            }
        }
    }

    /// Full synthetic grid (type x context x effect x remaining counters x prize
    /// option x attach option x draw 0) digested exactly as the reference harness
    /// digests the trainer's selection transform on the same rows (synthetic
    /// override ids 901 / 902, own Active id 777).
    #[test]
    fn served_selection_mask_matches_reference_grid() {
        let mut desc = crate::schema::SchemaDescriptor::reference_v4();
        desc.overrides.energy_fetch_attach_ext_id = 901;
        desc.overrides.card_only_reparent_ext_id = 902;
        let cfg = LiveMaskConfig::default();
        let mut h = Fnv(0xCBF2_9CE4_8422_2325);
        let mut card = Fnv(0xCBF2_9CE4_8422_2325);
        let mut cards_kept = 0;
        let mut n = 0;
        for ty in [0, 3, 8, 9] {
            for ctx in [0, 1, 2, 3, 4, 7, 14, 16, 21] {
                for eff in [0, 901, 902, 555] {
                    for rem in [None, Some(0), Some(3)] {
                        for prize in [false, true] {
                            for attach in [false, true] {
                                for d0 in [0.01, 0.1, 0.3, 0.6] {
                                    let mut f = SelectionFields {
                                        select_type: ty,
                                        context: ctx,
                                        effect: eff,
                                        valid_type: true,
                                        valid_context: true,
                                        valid_effect: eff != 0,
                                        remain_damage: rem.unwrap_or(0),
                                        valid_remain_damage: rem.is_some(),
                                        ..SelectionFields::default()
                                    };
                                    let inputs = SelectionInputs {
                                        has_prize_option: prize,
                                        has_attach_option: attach,
                                        own_active_ext: 777,
                                    };
                                    served_selection_mask(&cfg, &desc, d0, &inputs, &mut f);
                                    for v in [
                                        f.select_type,
                                        i32::from(f.valid_type),
                                        f.context,
                                        i32::from(f.valid_context),
                                        f.effect,
                                        i32::from(f.valid_effect),
                                        f.remain_damage,
                                        i32::from(f.valid_remain_damage),
                                    ] {
                                        h.eat(i64::from(v));
                                    }
                                    card.eat(i64::from(f.card));
                                    card.eat(i64::from(f.valid_card));
                                    cards_kept += usize::from(f.card != 0);
                                    n += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(n, 6912);
        assert_eq!(h.0, 0xcf25_ce42_4747_1b75, "selection transform diverged from reference");
        // Context card id and validity of the same rows, digested the same way.
        assert_eq!(cards_kept, 1032);
        assert_eq!(card.0, 0x3e75_9434_e210_9785, "context card diverged from reference");
    }

    /// Context-card outcomes of the reference transform on single grid rows
    /// (synthetic override ids 901 / 902, own Active id 777).
    #[test]
    fn served_selection_mask_derives_the_context_card() {
        let mut desc = crate::schema::SchemaDescriptor::reference_v4();
        desc.overrides.energy_fetch_attach_ext_id = 901;
        desc.overrides.card_only_reparent_ext_id = 902;
        let cfg = LiveMaskConfig::default();
        let run = |ty, ctx, eff, attach, d0| {
            let mut f = SelectionFields {
                select_type: ty,
                context: ctx,
                effect: eff,
                valid_type: true,
                valid_context: true,
                valid_effect: eff != 0,
                ..SelectionFields::default()
            };
            let inputs = SelectionInputs {
                has_attach_option: attach,
                own_active_ext: 777,
                ..SelectionInputs::default()
            };
            served_selection_mask(&cfg, &desc, d0, &inputs, &mut f);
            (f.card, f.valid_card, f.effect, f.valid_effect)
        };
        // Entity prompt: the effect source names both the card and the effect.
        assert_eq!(run(3, 13, 555, false, 0.3), (555, true, 555, true));
        // Card-only prompts keep the card and lose the effect: attach-target of
        // the fetch-attach override, the reparent override, and promotion.
        assert_eq!(run(3, 21, 901, true, 0.3), (901, true, 0, false));
        assert_eq!(run(3, 4, 902, false, 0.3), (902, true, 0, false));
        // A switch without an effect source names the own Active.
        assert_eq!(run(3, 3, 0, false, 0.3), (777, true, 0, false));
        // Damage allocation is not an entity prompt: the card borrows the effect.
        assert_eq!(run(3, 14, 555, false, 0.3), (555, true, 555, true));
        // Text prompt: card and effect survive together below the pair threshold only.
        assert_eq!(run(8, 7, 555, false, 0.1), (555, true, 555, true));
        assert_eq!(run(8, 7, 555, false, 0.3), (0, false, 0, false));
        // Action prompts never carry a card.
        assert_eq!(run(0, 0, 555, false, 0.3), (0, false, 0, false));
        // No origin at all: nothing to name.
        assert_eq!(run(3, 13, 0, false, 0.3), (0, false, 0, false));
    }

    fn card_row(zone: i32, owner: i32, ext_id: i32) -> CardRow {
        CardRow {
            r: VisibleCardRef {
                def_id: CardDefId(0),
                ext_id,
            },
            src: CardSrc::OwnHand,
            zone,
            owner,
            parent: None,
        }
    }

    fn option(area: i32, src: (Family, usize), tgt: Option<(Family, usize)>) -> F4Row {
        let row = |(fam, idx)| RowRef { fam, idx };
        F4Row {
            ty: 3,
            area,
            src: Some(row(src)),
            tgt: tgt.map(row),
            ..F4Row::default()
        }
    }

    /// `(F1a rows as (ext id, zone, owner, count), F1b ext ids, F4 (src, tgt)
    /// token rows, F4 areas)` of a snapshot plan over 9 F5 rows and `n_f2` bodies.
    #[allow(clippy::type_complexity)]
    fn planned(
        desc: &crate::schema::SchemaDescriptor,
        n_f2: i64,
        context: i32,
        effect_ext: i32,
        buckets: [u8; 5],
        cards: &[CardRow],
        mut f4: Vec<F4Row>,
    ) -> (Vec<(i32, i32, i32, i32)>, Vec<i32>, Vec<(i64, i64)>, Vec<i32>) {
        let z = desc.zone_codes;
        let zones = [(z.deck, 0), (z.prizes, 0), (z.hand, 1), (z.deck, 1), (z.prizes, 1)];
        let hidden: [(i32, i32, u8); 5] = std::array::from_fn(|i| (zones[i].0, zones[i].1, buckets[i]));
        let code = PromptCode {
            select_type: 4,
            context,
        };
        let plan = snapshot_plan(desc, code, effect_ext, &hidden, &[], cards, &mut f4);
        assert!(plan.hidden.iter().all(|h| h.evidence), "snapshot rows are evidence-backed");
        let n_f1a = plan.hidden.len() as i64;
        let n_f1b = plan.seen.len() as i64;
        let offset = [0, 9, 9 + n_f2, 9 + n_f2 + n_f1a, 9 + n_f2 + n_f1a + n_f1b, 0];
        let at = |r: Option<RowRef>| r.map_or(-1, |r| plan.token_row(&offset, r));
        (
            plan.hidden.iter().map(|h| (h.ext_id, h.zone, h.owner, h.count)).collect(),
            plan.seen.iter().map(|&k| cards[k].r.ext_id).collect(),
            f4.iter().map(|r| (at(r.src), at(r.tgt))).collect(),
            f4.iter().map(|r| r.area).collect(),
        )
    }

    /// Reference vectors: the trainer's snapshot transform run on the same
    /// synthetic native rows (recon directive id 901 here).
    #[test]
    fn snapshot_plan_matches_reference_vectors() {
        use Family::{F1a, F1b, F2};
        let mut desc = crate::schema::SchemaDescriptor::reference_v4();
        desc.overrides.recon_directive_ext_id = 901;
        let (z, a) = (desc.zone_codes, desc.area_codes);
        let recon = desc.selection_contexts.recon_context;

        // Empty buckets are dropped. A reference to a dropped bucket lands on the
        // last kept row before it, or on the row preceding F1a when there is none.
        let cards = [
            card_row(z.hand, 0, 501),
            card_row(z.hand, 0, 502),
            card_row(z.discard, 1, 503),
            card_row(z.discard, 1, 504),
        ];
        let f4 = vec![
            option(a.hand, (F1b, 0), None),
            option(a.hand, (F1b, 1), Some((F2, 1))),
            option(a.prize, (F1a, 1), None),
            option(a.deck, (F1a, 0), None),
            option(a.hand, (F1a, 2), None),
            option(a.deck, (F1a, 4), Some((F1b, 3))),
        ];
        let (f1a, f1b, refs, areas) = planned(&desc, 2, 22, 555, [0, 6, 0, 38, 6], &cards, f4);
        assert_eq!(f1a, [(0, z.prizes, 0, 6), (0, z.deck, 1, 38), (0, z.prizes, 1, 6)]);
        assert_eq!(f1b, [501, 502, 503, 504]);
        assert_eq!(refs, [(14, -1), (15, 10), (11, -1), (10, -1), (11, -1), (13, 17)]);
        assert_eq!(areas, [a.hand, a.hand, a.prize, a.deck, a.hand, a.deck]);

        // Top-deck look: own looking cards become named own-deck rows after the
        // buckets, their options move to the deck area, the opponent-owned
        // looking card stays.
        let look_cards = || {
            vec![
                card_row(z.hand, 0, 501),
                card_row(z.looking, 0, 502),
                card_row(z.looking, 0, 503),
                card_row(z.discard, 1, 504),
                card_row(z.looking, 0, 505),
                card_row(z.looking, 1, 506),
            ]
        };
        let cards = look_cards();
        let f4 = || {
            vec![
                option(a.trash, (F1b, 1), None),
                option(a.trash, (F1b, 4), None),
                option(a.trash, (F1b, 2), Some((F2, 0))),
                option(a.hand, (F1b, 0), None),
                option(a.trash, (F1b, 5), None),
                option(a.trash, (F1b, 3), Some((F1b, 4))),
                option(a.prize, (F1a, 1), None),
            ]
        };
        let buckets = [
            (0, z.deck, 0, 40),
            (0, z.prizes, 0, 6),
            (0, z.hand, 1, 5),
            (0, z.deck, 1, 38),
            (0, z.prizes, 1, 6),
        ];
        let named = [(502, z.deck, 0, 1), (503, z.deck, 0, 1), (505, z.deck, 0, 1)];
        let (f1a, f1b, refs, areas) = planned(&desc, 1, recon, 901, [40, 6, 5, 38, 6], &cards, f4());
        assert_eq!(f1a, [&buckets[..], &named[..]].concat());
        assert_eq!(f1b, [501, 504, 506]);
        assert_eq!(refs, [(15, -1), (17, -1), (16, 9), (18, -1), (20, -1), (19, 17), (11, -1)]);
        assert_eq!(areas, [a.deck, a.deck, a.deck, a.hand, a.trash, a.trash, a.prize]);

        // Same prompt from another effect source: nothing moves.
        let unmoved = (
            buckets.to_vec(),
            vec![501, 502, 503, 504, 505, 506],
            vec![(16, -1), (19, -1), (17, 9), (15, -1), (20, -1), (18, 19), (11, -1)],
            vec![a.trash, a.trash, a.trash, a.hand, a.trash, a.trash, a.prize],
        );
        assert_eq!(planned(&desc, 1, recon, 555, [40, 6, 5, 38, 6], &cards, f4()), unmoved);
        // Same effect source under another prompt context: nothing moves.
        assert_eq!(planned(&desc, 1, 22, 901, [40, 6, 5, 38, 6], &cards, f4()), unmoved);

        // Recon directive, but no option offers an own looking card: nothing moves.
        let none_offered = vec![option(a.hand, (F1b, 0), None), option(a.trash, (F1b, 5), None)];
        let (f1a, f1b, refs, _) = planned(&desc, 1, recon, 901, [40, 6, 5, 38, 6], &cards, none_offered);
        assert_eq!((f1a.len(), f1b.len()), (5, 6));
        assert_eq!(refs, [(15, -1), (20, -1)]);

        // A looking card offered only as a target still triggers the look, and
        // only source references change the option area.
        let as_target = vec![option(a.hand, (F1b, 0), Some((F1b, 2)))];
        let (f1a, f1b, refs, areas) = planned(&desc, 1, recon, 901, [40, 6, 5, 38, 6], &cards, as_target);
        assert_eq!((f1a.len(), f1b), (8, vec![501, 504, 506]));
        assert_eq!((refs, areas), (vec![(18, 16)], vec![a.hand]));

        // Look with empty buckets: named rows follow the kept buckets.
        let mut more = look_cards();
        more.extend((0..3).map(|_| card_row(z.hand, 0, 507)));
        let (f1a, f1b, refs, _) = planned(&desc, 1, recon, 901, [0, 6, 0, 38, 6], &more, f4());
        assert_eq!(f1a, [&[buckets[1], buckets[3], buckets[4]][..], &named[..]].concat());
        assert_eq!(f1b, [501, 504, 506, 507, 507, 507]);
        assert_eq!(refs, [(13, -1), (15, -1), (14, 9), (16, -1), (18, -1), (17, 15), (10, -1)]);
    }

    #[test]
    fn known_deck_tops_become_positioned_named_rows_after_the_buckets() {
        let known = [
            KnownTop { ext_id: 901, owner: 0, position: 1 },
            KnownTop { ext_id: 902, owner: 0, position: 2 },
            KnownTop { ext_id: 777, owner: 1, position: 1 },
        ];
        let buckets = [(2, 0, 38), (4, 0, 6), (1, 1, 5), (2, 1, 0), (4, 1, 6)];
        let rows = |plan: &RowPlan| -> Vec<(i32, i32, i32, u8)> {
            plan.hidden.iter().filter(|h| h.bucket.is_none()).map(|h| (h.ext_id, h.zone, h.owner, h.deck_pos)).collect()
        };
        let expect = [(901, 2, 0, 1), (902, 2, 0, 2), (777, 2, 1, 1)];
        let native = RowPlan::native(&buckets, &known, 2, 3);
        assert_eq!(native.hidden.len(), 8);
        assert_eq!(rows(&native), expect);
        assert!(native.hidden[5..].iter().all(|h| h.evidence && h.count == 1));
        assert_eq!(native.hidden_at, [0, 1, 2, 3, 4], "bucket references are unchanged");
        assert!(native.hidden[..5].iter().all(|h| h.deck_pos == 0));
        // Snapshot: empty buckets drop, named deck tops follow the kept buckets in order.
        let snap = RowPlan::snapshot(&buckets, &known, &[], &[], 2);
        assert_eq!(snap.hidden.len(), 7);
        assert_eq!(rows(&snap), expect);
        assert_eq!(snap.hidden_at, [0, 1, 2, 2, 3]);
    }

    #[test]
    fn native_row_plan_is_the_identity() {
        let plan = RowPlan::native(&[(2, 0, 40), (4, 0, 0), (1, 1, 5), (2, 1, 0), (4, 1, 6)], &[], 2, 3);
        assert_eq!(plan.hidden.len(), 5, "native keeps empty buckets");
        assert!(plan.hidden.iter().all(|h| !h.evidence && h.ext_id == 0));
        assert_eq!(plan.seen, [0, 1, 2]);
        let offset = [0, 9, 11, 16, 19, 0];
        let at = |fam, idx| plan.token_row(&offset, RowRef { fam, idx });
        assert_eq!((at(Family::F1a, 3), at(Family::F1b, 2), at(Family::F2, 1)), (14, 18, 10));
    }

    #[test]
    fn served_selection_mask_spot_checks() {
        let desc = crate::schema::SchemaDescriptor::reference_v4();
        let cfg = LiveMaskConfig::default();
        let run = |ty, ctx, eff, rem: Option<i32>, d0| {
            let mut f = SelectionFields {
                select_type: ty,
                context: ctx,
                effect: eff,
                valid_type: true,
                valid_context: true,
                valid_effect: eff != 0,
                remain_damage: rem.unwrap_or(0),
                valid_remain_damage: rem.is_some(),
                ..SelectionFields::default()
            };
            served_selection_mask(&cfg, &desc, d0, &SelectionInputs::default(), &mut f);
            f
        };
        // Damage allocation with counters left keeps the budget; otherwise zeroed.
        let f = run(3, 14, 0, Some(3), 0.3);
        assert_eq!((f.remain_damage, f.valid_remain_damage), (3, true));
        let f = run(3, 21, 0, Some(3), 0.3);
        assert_eq!((f.remain_damage, f.valid_remain_damage), (0, false));
        // Text prompt: effect kept and context hidden below the pair threshold.
        let f = run(8, 7, 555, None, 0.1);
        assert_eq!((f.effect, f.valid_effect, f.context, f.valid_context), (555, true, 0, false));
        // Text prompt between thresholds: effect dropped, context kept.
        let f = run(8, 7, 555, None, 0.3);
        assert_eq!((f.effect, f.context, f.valid_context), (0, 7, true));
        // Switch is re-labelled as promotion and keeps its context.
        let f = run(3, 3, 0, None, 0.3);
        assert_eq!((f.context, f.valid_context, f.effect), (4, true, 0));
        // Setup zeroes type (validity kept), context, and effect.
        let f = run(1, 1, 555, None, 0.3);
        assert_eq!((f.select_type, f.valid_type, f.context, f.valid_context), (0, true, 0, false));
    }

    /// Unknown-opponent-id picks against the reference harness: both rates, eligible
    /// counts 0..=6 (truncated to 5 eligible rows by the harness's 8-row layout).
    #[test]
    fn served_unknown_pick_matches_reference_grid() {
        const WANT: &str = "........................................000000000000000.........................001110011100111.........................001220012200122.........................002330023300233.........................012440124401244.........................012440124401244.................................................................000000000000000000000000000000..........001110011100111001110011100111..........001220012200122001220012200122..........002330023300233002330023300233..........012440124401244012440124401244..........012440124401244012440124401244..........";
        let mut got = String::new();
        let mut h = Fnv(0xCBF2_9CE4_8422_2325);
        for rate in [(79, 1659), (1, 2)] {
            for n_el in 0..7usize {
                for d2 in [0.0, 0.03, 0.0602, 0.0603, 0.5, 0.62, 0.64, 0.99] {
                    for d3 in [0.0, 0.2, 0.5, 0.8, 0.999] {
                        let pick = served_unknown_pick(rate, d2, d3, n_el.min(5));
                        got.push(pick.map_or('.', |k| char::from(b'0' + k as u8)));
                        h.eat(pick.map_or(-1, |k| k as i64));
                    }
                }
            }
        }
        assert_eq!(got, WANT);
        assert_eq!(h.0, 0xb656_d131_5eac_ff97);
        assert_eq!(served_unknown_pick((0, 1), 0.0, 0.0, 3), None);
    }
}
