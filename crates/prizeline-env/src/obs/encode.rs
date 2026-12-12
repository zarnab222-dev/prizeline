//! Decision encoding: redacted visible card refs -> family token rows, plus
//! the binding of each adapter action column to its F4 option row and the
//! card / board rows it references.

use prizeline_core::{
    Action, ActionList, CardDefId, MAX_BOARD_SLOTS, MAX_CARDS, MatchSpec, MatchState, PromptKind,
    Seat, VisibleBoardSlotRefs, VisibleCardRef, VisibleCardRefs, active_slot, bench_slot,
    state::{
        COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED, COND_POISONED,
        SEAT_FLAG_ENERGY_ATTACHED, SEAT_FLAG_KO_DURING_OPP_LAST_TURN, SEAT_FLAG_RETREATED,
        SEAT_FLAG_STADIUM_PLAYED, SEAT_FLAG_SUPPORTER_PLAYED,
    },
};

use crate::adapter::{ActionMap, AdapterChoice};
use crate::schema::{ArrayId, DType, Family, PromptCode, ResolvedSchema, SemanticField as S};
use crate::vocab::VocabRemap;

use super::buffers::{PackedObs, PackedSlab, f16_bits_to_f32, f32_to_f16_bits};
use super::mask::{
    KnownTop, MaskKey, ObsMode, RowPlan, SelectionFields, SelectionInputs, fill_snapshot_plan,
    live_mask_draws, served_selection_mask, served_unknown_pick,
};
use super::{Cells, EncodedObs};

/// F5 row of the SELECTION token.
const SELECTION_ROW: usize = 3;

// ---------------------------------------------------------------------------
// Row model and the typed cell writer.
// ---------------------------------------------------------------------------

/// Inputs describing one decision to encode.
pub(crate) struct DecisionView<'a> {
    pub st: &'a MatchState,
    pub spec: &'a MatchSpec,
    pub ext: &'a [i32; MAX_CARDS],
    pub viewer: Seat,
    pub map: &'a ActionMap,
    pub key: MaskKey,
    /// Reconstructed positions can lack a historical decision count.
    pub dec_idx: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CardSrc {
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

pub(super) struct CardRow {
    pub(super) r: VisibleCardRef,
    pub(super) src: CardSrc,
    pub(super) zone: i32,
    pub(super) owner: i32,
    pub(super) parent: Option<usize>,
    pub(super) count: u8,
    pub(super) raw_index: i32,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct RowRef {
    pub(super) fam: Family,
    pub(super) idx: usize,
}

#[derive(Default)]
pub(super) struct F4Row {
    pub(super) ty: i32,
    pub(super) area: i32,
    pub(super) src: Option<RowRef>,
    pub(super) tgt: Option<RowRef>,
    pub(super) attack_id: i32,
    pub(super) count: Option<i32>,
    pub(super) number: Option<i32>,
    pub(super) ordinal: Option<i32>,
}

/// Typed cell storage a `Writer` fills (`idx` is row-major within one array).
trait CellSink {
    /// Allocate zeroed cells for `counts` rows per family.
    fn begin(&mut self, schema: &ResolvedSchema, counts: &[u32; 6]);
    fn put(&mut self, arr: ArrayId, idx: usize, v: f64);
    /// `put(arr, idx, f64::from(v))` for an integer-dtype `arr`.
    fn put_i32(&mut self, arr: ArrayId, idx: usize, v: i32);
    /// `put(arr, idx, 0.0)`.
    fn put_zero(&mut self, arr: ArrayId, idx: usize);
    fn is_zero(&self, arr: ArrayId, idx: usize) -> bool;
    fn get_i32(&self, arr: ArrayId, idx: usize) -> i32;
}

/// Widened cells (unclamped `i32`, unrounded `f32`): the public `EncodedObs`.
struct WideSink(Vec<Cells>);

impl CellSink for WideSink {
    fn begin(&mut self, schema: &ResolvedSchema, counts: &[u32; 6]) {
        self.0 = ArrayId::ALL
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
    }

    #[inline]
    fn put(&mut self, arr: ArrayId, idx: usize, v: f64) {
        match &mut self.0[arr as usize] {
            Cells::Int(c) => c[idx] = v as i32,
            Cells::Float(c) => c[idx] = v as f32,
        }
    }

    #[inline]
    fn put_i32(&mut self, arr: ArrayId, idx: usize, v: i32) {
        match &mut self.0[arr as usize] {
            Cells::Int(c) => c[idx] = v,
            Cells::Float(c) => c[idx] = v as f32,
        }
    }

    #[inline]
    fn put_zero(&mut self, arr: ArrayId, idx: usize) {
        match &mut self.0[arr as usize] {
            Cells::Int(c) => c[idx] = 0,
            Cells::Float(c) => c[idx] = 0.0,
        }
    }

    fn is_zero(&self, arr: ArrayId, idx: usize) -> bool {
        match &self.0[arr as usize] {
            Cells::Int(c) => c[idx] == 0,
            Cells::Float(c) => c[idx] == 0.0,
        }
    }

    fn get_i32(&self, arr: ArrayId, idx: usize) -> i32 {
        match &self.0[arr as usize] {
            Cells::Int(c) => c[idx],
            Cells::Float(c) => c[idx] as i32,
        }
    }
}

/// Native wire-dtype cells appended to a `PackedSlab`, narrowed at write time
/// exactly as `assemble` narrows widened cells (`i32` saturating cast then
/// clamp; `f32` cast then binary16 round-to-nearest-even).
struct PackedSink<'s> {
    slab: &'s mut PackedSlab,
    off: [usize; ArrayId::COUNT],
}

impl CellSink for PackedSink<'_> {
    fn begin(&mut self, schema: &ResolvedSchema, counts: &[u32; 6]) {
        for a in ArrayId::ALL {
            let n = counts[a.family() as usize] as usize * schema.width(a);
            self.off[a as usize] = self.slab.grow(a.dtype(), n);
        }
    }

    #[inline]
    fn put(&mut self, arr: ArrayId, idx: usize, v: f64) {
        let i = self.off[arr as usize] + idx;
        let s = &mut *self.slab;
        match arr.dtype() {
            DType::I8 => s.i8s[i] = (v as i32).clamp(i32::from(i8::MIN), i32::from(i8::MAX)) as i8,
            DType::I16 => {
                s.i16s[i] = (v as i32).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
            }
            DType::I32 => s.i32s[i] = v as i32,
            DType::F16 => s.f16s[i] = f32_to_f16_bits(v as f32),
            DType::F32 => s.f32s[i] = v as f32,
        }
    }

    #[inline]
    fn put_i32(&mut self, arr: ArrayId, idx: usize, v: i32) {
        let i = self.off[arr as usize] + idx;
        let s = &mut *self.slab;
        match arr.dtype() {
            DType::I8 => s.i8s[i] = v.clamp(i32::from(i8::MIN), i32::from(i8::MAX)) as i8,
            DType::I16 => s.i16s[i] = v.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16,
            DType::I32 => s.i32s[i] = v,
            DType::F16 => s.f16s[i] = f32_to_f16_bits(v as f32),
            DType::F32 => s.f32s[i] = v as f32,
        }
    }

    #[inline]
    fn put_zero(&mut self, arr: ArrayId, idx: usize) {
        let i = self.off[arr as usize] + idx;
        let s = &mut *self.slab;
        match arr.dtype() {
            DType::I8 => s.i8s[i] = 0,
            DType::I16 => s.i16s[i] = 0,
            DType::I32 => s.i32s[i] = 0,
            DType::F16 => s.f16s[i] = 0,
            DType::F32 => s.f32s[i] = 0.0,
        }
    }

    /// Exact for every dtype except a nonzero `f32` that rounds to a binary16
    /// zero, which no schema places in a masked SELECTION column.
    fn is_zero(&self, arr: ArrayId, idx: usize) -> bool {
        let i = self.off[arr as usize] + idx;
        match arr.dtype() {
            DType::I8 => self.slab.i8s[i] == 0,
            DType::I16 => self.slab.i16s[i] == 0,
            DType::I32 => self.slab.i32s[i] == 0,
            DType::F16 => self.slab.f16s[i] & 0x7FFF == 0,
            DType::F32 => self.slab.f32s[i] == 0.0,
        }
    }

    fn get_i32(&self, arr: ArrayId, idx: usize) -> i32 {
        let i = self.off[arr as usize] + idx;
        match arr.dtype() {
            DType::I8 => i32::from(self.slab.i8s[i]),
            DType::I16 => i32::from(self.slab.i16s[i]),
            DType::I32 => self.slab.i32s[i],
            DType::F16 => f16_bits_to_f32(self.slab.f16s[i]) as i32,
            DType::F32 => self.slab.f32s[i] as i32,
        }
    }
}

struct Writer<'a, K> {
    schema: &'a ResolvedSchema,
    sink: K,
}

impl<K: CellSink> Writer<'_, K> {
    fn get_i32(&self, arr: ArrayId, row: usize, col: usize) -> i32 {
        self.sink.get_i32(arr, row * self.schema.width(arr) + col)
    }

    /// Return `cur` unless a `StaticZeroGroup` cleared the mapped cell (or its
    /// validity bit) to zero, avoiding float truncation / double-scaling on
    /// scaled numeric columns.
    fn preserve_unless_zeroed(&self, row: usize, field: S, cur: (i32, bool)) -> (i32, bool) {
        let Some((arr, col, valid, _)) = self.schema.lookup[field as usize] else {
            return cur;
        };
        let val_zero = self.sink.is_zero(arr, row * self.schema.width(arr) + col as usize);
        let ok = valid.map_or(cur.1, |(va, vc)| self.get_i32(va, row, vc as usize) != 0);
        if val_zero && (!ok || cur.0 != 0) {
            (0, ok)
        } else {
            (cur.0, ok)
        }
    }

    #[inline]
    fn put(&mut self, arr: ArrayId, row: usize, col: usize, v: f64) {
        let idx = row * self.schema.width(arr) + col;
        self.sink.put(arr, idx, v);
    }

    #[inline]
    fn set(&mut self, row: usize, field: S, v: f64) {
        if let Some((arr, col, valid, scale)) = self.schema.lookup[field as usize] {
            let val = if arr.dtype().is_float() { v * f64::from(scale) } else { v };
            self.put(arr, row, col as usize, val);
            if let Some((varr, vcol)) = valid {
                self.put(varr, row, vcol as usize, 1.0);
            }
        }
    }

    /// `set(row, field, f64::from(v))` for a cell written at most once since
    /// `begin` zeroed it. Validation gives every non-F5 field its own column,
    /// so a zero value without a validity bit is already in place and is
    /// skipped. F5 columns are shared across token rows and always written.
    #[inline]
    fn set_i32(&mut self, row: usize, field: S, v: i32) {
        let Some((arr, col, valid, scale)) = self.schema.lookup[field as usize] else {
            return;
        };
        if v == 0 && valid.is_none() && arr.family() != Family::F5 {
            return;
        }
        let idx = row * self.schema.width(arr) + col as usize;
        if arr.dtype().is_float() {
            self.sink.put(arr, idx, f64::from(v) * f64::from(scale));
        } else {
            self.sink.put_i32(arr, idx, v);
        }
        if let Some((varr, vcol)) = valid {
            self.sink.put_i32(varr, row * self.schema.width(varr) + vcol as usize, 1);
        }
    }

    #[inline]
    fn set_bool(&mut self, row: usize, field: S, v: bool) {
        self.set_i32(row, field, i32::from(v));
    }

    /// Overwrite a field and its validity bit: an invalid field reads zero.
    fn assign(&mut self, row: usize, field: S, v: f64, is_valid: bool) {
        if let Some((arr, col, valid, scale)) = self.schema.lookup[field as usize] {
            let val = if is_valid {
                if arr.dtype().is_float() { v * f64::from(scale) } else { v }
            } else {
                0.0
            };
            self.put(arr, row, col as usize, val);
            if let Some((varr, vcol)) = valid {
                self.put(varr, row, vcol as usize, b(is_valid));
            }
        }
    }
}

fn b(v: bool) -> f64 {
    if v { 1.0 } else { 0.0 }
}

/// One F3 body-attack row.
struct AtkRow {
    body: usize,
    ordinal: usize,
    id: i32,
    cost_met: bool,
}

/// Reusable per-thread encode buffers. Holds no borrows, so a worker keeps
/// one for its whole lifetime and steady-state encoding allocates nothing here.
#[derive(Default)]
pub(crate) struct EncodeScratch {
    /// Legal-action buffer the pools fill before building the column map.
    pub action_list: ActionList,
    /// The decision's visible card refs, refilled in place.
    vis: VisibleCardRefs,
    rows: RowScratch,
}

/// Row lists built by `option_rows` and consumed by `encode_decision`.
#[derive(Default)]
struct RowScratch {
    /// Emitted F2 bodies as board slot indices (`vis.board[slot]`).
    bodies: Vec<usize>,
    cards: Vec<CardRow>,
    fetch_stage2_cards: Vec<VisibleCardRef>,
    /// Viewer-known top-of-deck cards, named and excluded from the deck buckets.
    known_top: Vec<KnownTop>,
    f4: Vec<F4Row>,
    f3: Vec<AtkRow>,
    opp_discard_rows: Vec<usize>,
    plan: RowPlan,
}

/// Scalar results of `option_rows` (row lists live in `EncodeScratch`).
struct OptionMeta {
    /// `(zone, owner, count)` of the five anonymous hidden-zone buckets.
    hidden: [(i32, i32, u8); 5],
    code: PromptCode,
    effect_ext: i32,
    context_card_ext: i32,
    slot_row: [usize; MAX_BOARD_SLOTS],
}

/// Emitted body at `slot` (present for every slot in `EncodeScratch::bodies`).
fn body_at(vis: &VisibleCardRefs, slot: usize) -> &VisibleBoardSlotRefs {
    vis.board[slot].as_ref().expect("emitted body slot is occupied")
}

fn board_row(rows: &[usize; MAX_BOARD_SLOTS], slot: usize) -> Option<RowRef> {
    let &idx = rows.get(slot)?;
    (idx != usize::MAX).then_some(RowRef {
        fam: Family::F2,
        idx,
    })
}

// ---------------------------------------------------------------------------
// Action-row binding.
// ---------------------------------------------------------------------------

fn option_rows(
    d: &crate::SchemaDescriptor,
    vocab: &VocabRemap,
    dv: &DecisionView<'_>,
    vis: &VisibleCardRefs,
    sc: &mut RowScratch,
) -> OptionMeta {
    let RowScratch {
        bodies,
        cards,
        fetch_stage2_cards,
        known_top,
        f4,
        ..
    } = sc;
    let st = dv.st;
    let viewer = dv.viewer;
    let opp = viewer.opponent();
    let rel = |seat: Seat| if seat == viewer { 0 } else { 1 };
    // ---- F2 bodies: viewer's revealed Active, Bench, then opponent's.
    bodies.clear();
    let mut slot_row = [usize::MAX; MAX_BOARD_SLOTS];
    for seat in [viewer, opp] {
        let act = active_slot(seat);
        for slot in act..act + 9 {
            if let Some(body) = &vis.board[slot]
                && body.root.is_some()
            {
                slot_row[slot] = bodies.len();
                bodies.push(slot);
            }
        }
    }

    // ---- Prompt code and effect source (pre-mask).
    let prompt = st.prompt_kind();
    let mut code: PromptCode = if dv.map.retreat_sub_prompt {
        d.retreat_bench_prompt
    } else if dv.map.opp_energy_flat_prompt {
        PromptCode {
            select_type: 4,
            context: 30,
        }
    } else {
        d.prompt_codes[prompt as usize]
    };
    if !dv.map.opp_energy_flat_prompt {
        if prompt == PromptKind::VmChooseSlot
            && st.prompt_remaining_damage_counters(dv.spec).is_some()
        {
            code.context = d.selection_contexts.damage_counter.0;
        } else if st.is_move_damage_target_prompt(dv.spec) {
            code.context = d.selection_contexts.damage_counter.1;
        } else if st.is_move_damage_count_prompt(dv.spec) {
            code.context = 40;
        } else if st.is_switch_active_prompt(dv.spec) {
            code.context = d.selection_contexts.switch;
        } else if st.is_top_deck_split_prompt(dv.spec) {
            code.context = d.selection_contexts.recon_context;
        }
    }
    let opp_energy_discard = st.is_opp_energy_discard_card_prompt(dv.spec);
    if opp_energy_discard {
        code.select_type = 4;
    }
    let effect_ext = vis.prompt_effect_source
        .or_else(|| vis.resolving_trainer.map(|(source, _)| source))
        .map_or(0, |r| r.ext_id);
    let is_fetch_attach = d.overrides.energy_fetch_attach_ext_id >= 0
        && effect_ext != 0
        && effect_ext == d.overrides.energy_fetch_attach_ext_id;
    let fetch_stage2 = is_fetch_attach
        && prompt == PromptKind::VmChooseCardDef
        && st.prompt_selection_bounds(dv.spec).is_some_and(|(_, _, sel, _)| sel >= 1);
    let fetch_stage3 = is_fetch_attach
        && prompt == PromptKind::VmChooseSlot
        && !vis.own_revealed.is_empty();
    let context_card_ext = if fetch_stage3 {
        vis.own_revealed.first().map_or(0, |r| r.ext_id)
    } else {
        0
    };

    // ---- F1b seen cards.
    let z = d.zone_codes;
    cards.clear();
    let push_all = |cards: &mut Vec<CardRow>,
                    list: &[VisibleCardRef],
                    src,
                    zone,
                    owner,
                    parent| {
        for (raw_i, &r) in list.iter().enumerate() {
            cards.push(CardRow {
                r,
                src,
                zone,
                owner,
                parent,
                count: 1,
                raw_index: raw_i as i32,
            });
        }
    };
    let push_grouped = |cards: &mut Vec<CardRow>,
                        list: &[VisibleCardRef],
                        src,
                        zone,
                        owner,
                        parent| {
        let start = cards.len();
        for (raw_i, &r) in list.iter().enumerate() {
            if let Some(existing) = cards[start..].iter_mut().find(|c| c.r.def_id == r.def_id) {
                existing.count = existing.count.saturating_add(1);
            } else {
                cards.push(CardRow {
                    r,
                    src,
                    zone,
                    owner,
                    parent,
                    count: 1,
                    raw_index: raw_i as i32,
                });
            }
        }
    };
    push_grouped(cards, &vis.own_hand, CardSrc::OwnHand, z.hand, 0, None);
    // Every `OwnHand` row, and nothing else, precedes this bound.
    let hand_end = cards.len();
    let look_owner = vis.revealed_deck_owner.map_or(0, rel);
    fetch_stage2_cards.clear();
    if fetch_stage2 {
        for &choice in &dv.map.options {
            let AdapterChoice::Native(Action::ChooseCardDef { def_id }) = choice else {
                continue;
            };
            if fetch_stage2_cards.iter().any(|r| r.def_id == def_id) {
                continue;
            }
            if let Some(&r) = vis.own_revealed.iter().find(|r| r.def_id == def_id) {
                fetch_stage2_cards.push(r);
            }
        }
    } else if fetch_stage3 {
        // The held attachment card moves to F1a as a named deck row below.
    } else if vis.revealed_deck_owner.is_some() {
        // Active full deck search: emit one row per distinct offered card in option order.
        let look_start = cards.len();
        for &choice in &dv.map.options {
            let AdapterChoice::Native(Action::ChooseCardDef { def_id }) = choice else {
                continue;
            };
            if cards[look_start..].iter().any(|c| c.r.def_id == def_id) {
                continue;
            }
            if let Some((raw_i, &r)) = vis
                .own_revealed
                .iter()
                .enumerate()
                .find(|(_, r)| r.def_id == def_id)
            {
                cards.push(CardRow {
                    r,
                    src: CardSrc::OwnLooking,
                    zone: z.looking,
                    owner: look_owner,
                    parent: None,
                    count: 1,
                    raw_index: raw_i as i32,
                });
            }
        }
    } else {
        push_all(cards, &vis.own_revealed, CardSrc::OwnLooking, z.looking, look_owner, None);
    }
    push_all(
        cards,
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
        push_all(cards, &[card], CardSrc::HeldSearchChoice, z.looking, 0, None);
    }
    for seat in [viewer, viewer.opponent()] {
        for (_, _, group) in &vis.known_prize_groups[seat as usize] {
            push_all(cards, group, CardSrc::KnownPrize, z.prizes, rel(seat), None);
        }
        for &(_, card) in &vis.known_prizes[seat as usize] {
            push_all(cards, &[card], CardSrc::KnownPrize, z.prizes, rel(seat), None);
        }
    }
    let emit_opp_hand = !vis.opp_revealed_hand.is_empty() && st.is_opp_hand_pick_prompt(dv.spec);
    if emit_opp_hand {
        push_all(cards, &vis.opp_revealed_hand, CardSrc::OppHand, z.hand, 1, None);
    }
    if let Some((r, owner)) = vis.stadium {
        push_all(cards, &[r], CardSrc::Stadium, z.stadium, rel(owner), None);
        if let Some(partner) = vis.stadium_partner {
            push_all(cards, &[partner], CardSrc::Stadium, z.stadium, rel(owner), None);
        }
    }
    for (i, &slot) in bodies.iter().enumerate() {
        let body = body_at(vis, slot);
        let owner = rel(prizeline_core::state::slot_owner(slot));
        push_all(cards, &body.under_evolutions, CardSrc::PreEvo(slot), z.attached, owner, Some(i));
        push_all(cards, &body.attached_energy, CardSrc::Energy(slot), z.attached, owner, Some(i));
        push_all(cards, &body.attached_tools, CardSrc::Tool(slot), z.attached, owner, Some(i));
    }
    push_grouped(cards, &vis.own_discard, CardSrc::OwnDiscard, z.discard, 0, None);
    push_grouped(cards, &vis.opp_discard, CardSrc::OppDiscard, z.discard, 1, None);
    push_all(cards, &vis.own_lost, CardSrc::OwnLost, z.discard, 0, None);
    push_all(cards, &vis.opp_lost, CardSrc::OppLost, z.discard, 1, None);

    // ---- F1a anonymous hidden-zone counts (cards already emitted elsewhere excluded).
    let opp_hand_emitted = if emit_opp_hand { vis.opp_revealed_hand.len() as u8 } else { 0 };
    let opp_hand_anon = vis.opp_hand_len.saturating_sub(opp_hand_emitted);
    let known_prize_count = |seat: Seat| {
        let i = seat as usize;
        (vis.known_prizes[i].len() + vis.known_prize_groups[i].iter().map(|g| g.2.len()).sum::<usize>()) as u8
    };
    let own_deck_named = vis.own_deck_known_top.len()
        + if fetch_stage2 { fetch_stage2_cards.len() } else { 0 };
    let hidden = [
        (z.deck, 0, vis.own_deck_len.saturating_sub(own_deck_named as u8)),
        (z.prizes, 0, vis.own_prizes_len - known_prize_count(viewer)),
        (z.hand, 1, opp_hand_anon),
        (z.deck, 1, vis.opp_deck_len.saturating_sub(vis.opp_deck_known_top.len() as u8)),
        (z.prizes, 1, vis.opp_prizes_len - known_prize_count(viewer.opponent())),
    ];
    let pending_len = vis.own_pending_top.len();
    known_top.clear();
    known_top.extend(vis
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
        ));
    let fetch_f1a_start = hidden.len() + known_top.len();
    if fetch_stage2 {
        for r in fetch_stage2_cards.iter() {
            known_top.push(KnownTop {
                ext_id: r.ext_id,
                owner: 0,
                position: 0,
            });
        }
    } else if fetch_stage3
        && let Some(&r) = vis.own_revealed.first()
    {
        known_top.push(KnownTop {
            ext_id: r.ext_id,
            owner: 0,
            position: 0,
        });
    }
    // ---- F4 options.
    let own_act = active_slot(viewer);
    let cards: &Vec<CardRow> = cards;
    let fetch_stage2_cards: &Vec<VisibleCardRef> = fetch_stage2_cards;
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
    let hand_card = |def: CardDefId| {
        cards[..hand_end]
            .iter()
            .position(|c| c.r.def_id == def)
            .map(|idx| RowRef {
                fam: Family::F1b,
                idx,
            })
    };
    f4.clear();
    for &choice in &dv.map.options {
        let row = match choice {
            AdapterChoice::VirtualRetreat => F4Row {
                ty: t.retreat,
                area: 0,
                src: body_ref(own_act),
                ..F4Row::default()
            },
            AdapterChoice::DiscardOppHostEnergy { slot, def_id } => {
                let s = usize::from(slot);
                let energy_row = card_ref(&|c| {
                    c.r.def_id == def_id && matches!(c.src, CardSrc::Energy(x) if x == s)
                });
                F4Row {
                    ty: t.energy,
                    area: slot_area(s),
                    src: body_ref(s),
                    tgt: energy_row,
                    count: Some(1),
                    ..F4Row::default()
                }
            }
            AdapterChoice::Native(action) => match action {
                Action::SetupPlaceActive { def_id } | Action::SetupPlaceBench { def_id } => F4Row {
                    ty: t.card,
                    area: a.hand,
                    src: hand_card(def_id),
                    ..F4Row::default()
                },
                Action::PlayBasicToBench { def_id } | Action::PlayTrainer { def_id } => F4Row {
                    ty: t.play,
                    area: 0,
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
                    area: 0,
                    src: body_ref(own_act),
                    tgt: body_ref(bench_slot as usize),
                    ..F4Row::default()
                },
                Action::Attack { attack_idx } => {
                    let attack_id = st
                        .attack_sources(dv.spec, own_act)
                        .nth(usize::from(attack_idx / 2))
                        .map_or(0, |card| {
                            vocab.attack_id(
                                dv.ext[card.0 as usize],
                                dv.spec.def_id_of(card),
                                usize::from(attack_idx % 2),
                            )
                        });
                    F4Row {
                        ty: t.attack,
                        area: 0,
                        src: body_ref(own_act),
                        attack_id,
                        ..F4Row::default()
                    }
                }
                Action::EndTurn => F4Row {
                    ty: t.end,
                    ..F4Row::default()
                },
                Action::ResolveTrigger {
                    slot,
                    def_id,
                    subject_slot,
                } => F4Row {
                    ty: t.card,
                    src: card_ref(&|c| {
                        c.r.def_id == def_id
                            && matches!(
                                c.src,
                                CardSrc::Energy(s) | CardSrc::Tool(s) if s == usize::from(slot)
                            )
                    })
                    .or_else(|| body_ref(usize::from(slot))),
                    tgt: (subject_slot != u8::MAX)
                        .then(|| body_ref(usize::from(subject_slot)))
                        .flatten(),
                    ..F4Row::default()
                },
                Action::ResolveEndEffect {
                    slot,
                    def_id,
                    discard,
                } => F4Row {
                    ty: if discard { t.energy_card } else { t.card },
                    tgt: body_ref(slot as usize),
                    src: card_ref(&|c| {
                        c.r.def_id == def_id
                            && matches!(
                                c.src,
                                CardSrc::Energy(s) | CardSrc::Tool(s) if s == usize::from(slot)
                            )
                    })
                    .or_else(|| body_ref(slot as usize)),
                    ..F4Row::default()
                },
                Action::Mulligan => F4Row {
                    ty: t.no,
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
                    let own = |s: CardSrc| {
                        matches!(s, CardSrc::Energy(slot)
                            if prizeline_core::state::slot_owner(slot) == viewer)
                    };
                    // Removal prompts bind to the engine's publicly selected host body.
                    let on_host = |s: CardSrc| {
                        matches!((s, host_slot), (CardSrc::Energy(x) | CardSrc::Tool(x), Some(h)) if x == h)
                    };
                    let looking = |s: CardSrc| s == CardSrc::OwnLooking;
                    let pick_source = st.prompt_pick_source(dv.spec);
                    let preds: &[&dyn Fn(CardSrc) -> bool] = match prompt {
                        PromptKind::ChooseDeckSearchCard | PromptKind::ChooseTopDeckKeep => {
                            &[&looking]
                        }
                        PromptKind::VmChooseCardDef if host_payment => &[&on_host],
                        PromptKind::ChooseRetreatEnergy | PromptKind::ChooseOpponentEnergyCard => {
                            &[&on_host]
                        }
                        _ if pick_source == Some((viewer, prizeline_core::PickZone::Hand)) => {
                            &[&|s| s == CardSrc::OwnHand]
                        }
                        _ if pick_source == Some((viewer, prizeline_core::PickZone::Discard)) => {
                            &[&|s| s == CardSrc::OwnDiscard]
                        }
                        _ if pick_source == Some((viewer, prizeline_core::PickZone::Deck)) => {
                            &[&looking]
                        }
                        _ if pick_source == Some((opp, prizeline_core::PickZone::Hand)) => {
                            &[&|s| s == CardSrc::OppHand]
                        }
                        _ if pick_source == Some((opp, prizeline_core::PickZone::Discard)) => {
                            &[&|s| s == CardSrc::OppDiscard]
                        }
                        _ if pick_source == Some((opp, prizeline_core::PickZone::Deck)) => {
                            &[&looking]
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
                    if fetch_stage2 {
                        let f1a_idx = fetch_stage2_cards
                            .iter()
                            .position(|r| r.def_id == def_id)
                            .map(|k| RowRef {
                                fam: Family::F1a,
                                idx: fetch_f1a_start + k,
                            });
                        F4Row {
                            ty: t.card,
                            area: a.deck,
                            src: f1a_idx,
                            ..F4Row::default()
                        }
                    } else {
                        let src = preds
                            .iter()
                            .find_map(|p| card_ref(&|c| c.r.def_id == def_id && p(c.src)));
                        if prompt == PromptKind::ChooseRetreatEnergy || opp_energy_discard {
                            F4Row {
                                ty: t.energy,
                                area: host_slot.map_or(0, slot_area),
                                src: host_slot.and_then(body_ref),
                                tgt: src,
                                count: Some(1),
                                ..F4Row::default()
                            }
                        } else {
                            let (ty, area) = match src.map(|r| cards[r.idx].src) {
                                Some(CardSrc::Energy(_)) => (t.energy_card, a.energy),
                                Some(CardSrc::Tool(_)) => (t.tool_card, a.tool),
                                Some(CardSrc::OwnHand | CardSrc::OppHand) => (t.card, a.hand),
                                Some(CardSrc::OwnDiscard | CardSrc::OppDiscard) => (t.card, a.trash),
                                Some(CardSrc::OwnLooking | CardSrc::HeldSearchChoice) => {
                                    (t.card, a.looking)
                                }
                                None => (t.card, a.deck),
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

    OptionMeta {
        hidden,
        code,
        effect_ext,
        context_card_ext,
        slot_row,
    }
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
    let mut vis = VisibleCardRefs::default();
    dv.st.fill_visible_card_refs(dv.spec, dv.viewer, dv.ext, false, &mut vis);
    let mut rows = RowScratch::default();
    let meta = option_rows(d, vocab, dv, &vis, &mut rows);
    let body = |i: usize| {
        let slot = rows.bodies[i];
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
            let mut target = r.tgt.filter(|t| t.fam == Family::F2).map(|t| body(t.idx));
            let index = match (r.src, r.tgt) {
                (
                    Some(RowRef { fam: Family::F2, idx: host }),
                    Some(RowRef { fam: Family::F1b, idx: card }),
                ) => {
                    target = Some(body(host));
                    rows.cards[card].raw_index
                }
                (
                    Some(RowRef {
                        fam: Family::F1b,
                        idx,
                    }),
                    _,
                ) => {
                    let card = &rows.cards[idx];
                    target = target.or_else(|| card.parent.map(body));
                    card.raw_index
                }
                (
                    Some(RowRef {
                        fam: Family::F2,
                        idx,
                    }),
                    _,
                ) => body(idx).1,
                (
                    Some(RowRef {
                        fam: Family::F1a,
                        idx,
                    }),
                    _,
                ) => r
                    .ordinal
                    .unwrap_or_else(|| idx.saturating_sub(meta.hidden.len()) as i32),
                _ => r.ordinal.or(r.number).unwrap_or(0),
            };
            let (in_play_area, in_play_index) = target.unwrap_or((-1, -1));
            let area = if r.ty == d.f4_types.play {
                d.area_codes.hand
            } else if r.ty == d.f4_types.attack {
                d.area_codes.active
            } else if r.src.is_some() {
                r.area
            } else {
                -1
            };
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

// ---------------------------------------------------------------------------
// Decision encoding.
// ---------------------------------------------------------------------------

/// Encode one decision into the widened public `EncodedObs`.
pub(crate) fn encode_wide(
    schema: &ResolvedSchema,
    vocab: &VocabRemap,
    mode: &ObsMode,
    dv: &DecisionView<'_>,
) -> EncodedObs {
    let mut sc = EncodeScratch::default();
    let (sink, counts, native_seq_rows) =
        encode_decision(schema, vocab, mode, dv, &mut sc, WideSink(Vec::new()));
    EncodedObs {
        counts,
        native_seq_rows,
        cells: sink.0,
    }
}

/// Encode one decision as native wire-dtype cells appended to `slab`.
pub(crate) fn encode_packed(
    schema: &ResolvedSchema,
    vocab: &VocabRemap,
    mode: &ObsMode,
    dv: &DecisionView<'_>,
    sc: &mut EncodeScratch,
    slab: &mut PackedSlab,
) -> PackedObs {
    let sink = PackedSink {
        slab,
        off: [0; ArrayId::COUNT],
    };
    let (sink, counts, native_seq_rows) = encode_decision(schema, vocab, mode, dv, sc, sink);
    PackedObs {
        counts,
        native_seq_rows,
        off: sink.off.map(|o| o as u32),
    }
}

/// Encode one decision for its chooser into `sink`; returns the filled sink,
/// the per-family row counts, and the native layout's sequence rows.
fn encode_decision<K: CellSink>(
    schema: &ResolvedSchema,
    vocab: &VocabRemap,
    mode: &ObsMode,
    dv: &DecisionView<'_>,
    sc: &mut EncodeScratch,
    sink: K,
) -> (K, [u32; 6], u32) {
    let d = &schema.desc;
    let (st, spec, viewer) = (dv.st, dv.spec, dv.viewer);
    let opp = viewer.opponent();
    let EncodeScratch { vis, rows, .. } = sc;
    st.fill_visible_card_refs(spec, viewer, dv.ext, false, vis);
    let vis: &VisibleCardRefs = vis;
    let masked = match mode {
        ObsMode::ServedLiveMasked(c) => Some(*c),
        ObsMode::NativePlayerView => None,
    };
    let rel = |seat: Seat| if seat == viewer { 0 } else { 1 };

    let OptionMeta {
        hidden,
        code,
        effect_ext,
        context_card_ext,
        slot_row,
    } = option_rows(d, vocab, dv, vis, rows);
    let RowScratch {
        bodies,
        cards,
        known_top,
        f4,
        f3,
        opp_discard_rows,
        plan,
        ..
    } = rows;
    let z = d.zone_codes;
    let a = d.area_codes;
    let t = d.f4_types;
    let own_act = active_slot(viewer);
    let body_ref = |slot| board_row(&slot_row, slot);

    if masked.is_some_and(|m| m.snapshot_belief) {
        fill_snapshot_plan(d, code, effect_ext, &hidden, known_top, cards, f4, plan);
    } else {
        plan.fill_native(&hidden, known_top, d.zone_codes.deck, cards.len());
    }
    let plan: &RowPlan = plan;
    let (bodies, cards): (&Vec<usize>, &Vec<CardRow>) = (bodies, cards);

    // ---- F3 body attacks.
    f3.clear();
    if !masked.is_some_and(|m| m.drop_f3) {
        for (i, &slot) in bodies.iter().enumerate() {
            let body = body_at(vis, slot);
            if body.root.is_none() {
                continue;
            }
            // F2 already encodes the root creature's own attacks (ordinals 0 and 1 on
            // `F2AttackId0`/`F2AttackId1`). Per the observation schema, F3 carries only
            // extra attacks (`ordinal >= 2`, i.e., `depth >= 1` from attached tools or
            // copied attack sources).
            let mut extra_sources = st.attack_sources(spec, slot).enumerate().skip(1).peekable();
            if extra_sources.peek().is_none() {
                continue;
            }
            let pool = st.attached_energy_pool(spec, slot);
            for (depth, source) in extra_sources {
                let def_id = spec.def_id_of(source);
                for (idx, atk) in spec.def(def_id).attacks.iter().enumerate() {
                    if let Some(atk) = atk {
                        let ordinal = 2 * depth + idx;
                        f3.push(AtkRow {
                            body: i,
                            ordinal,
                            id: vocab.attack_id(dv.ext[source.0 as usize], def_id, idx),
                            cost_met: st.attack_cost_met(
                                spec,
                                slot,
                                ordinal,
                                atk.cost,
                                &pool,
                            ),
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
        (tk.opponent_summary, 0),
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
    let abs = |r: Option<RowRef>| r.map_or(-1, |r| plan.token_row(&offset, r) as i32);

    let mut w = Writer { schema, sink };
    w.sink.begin(schema, &counts);

    // F2.
    let retreat_costs = st.effective_retreat_costs(spec);
    for (i, &slot) in bodies.iter().enumerate() {
        let body = body_at(vis, slot);
        let owner_seat = prizeline_core::state::slot_owner(slot);
        let is_active = slot == active_slot(owner_seat);
        w.set_i32(i, S::F2ParentRow, -1);
        w.set_i32(i, S::F2Zone, if is_active { z.active } else { z.bench });
        w.set_i32(i, S::F2Owner, rel(owner_seat));
        w.set_i32(i, S::F2Multiplicity, 1);
        w.set_bool(i, S::F2IsActive, is_active);
        let Some(root) = body.root else {
            w.set_i32(i, S::F2FaceDown, 1);
            continue;
        };
        let meta = vocab.meta(root.def_id);
        let def = spec.def(root.def_id);
        w.set_i32(i, S::F2EvidenceBacked, 1);
        w.set_i32(i, S::F2CardId, root.ext_id);
        for (k, field) in [S::F2AttackId0, S::F2AttackId1].into_iter().enumerate() {
            if def.attacks[k].is_some() {
                w.set_i32(i, field, vocab.attack_id(root.ext_id, root.def_id, k));
            }
        }
        let sc = body.special_conditions;
        if sc != 0 {
            w.set_bool(i, S::F2CondAsleep, sc & COND_ASLEEP != 0);
            w.set_bool(i, S::F2CondBurned, sc & COND_BURNED != 0);
            w.set_bool(i, S::F2CondConfused, sc & COND_CONFUSED != 0);
            w.set_bool(i, S::F2CondParalyzed, sc & COND_PARALYZED != 0);
            w.set_bool(i, S::F2CondPoisoned, sc & COND_POISONED != 0);
        }
        w.set_i32(i, S::F2Element, i32::from(meta.element));
        w.set_i32(i, S::F2Stage, i32::from(meta.stage));
        w.set_i32(i, S::F2Weakness, def.weakness.map_or(-1, |e| i32::from(e as u8)));
        w.set_i32(i, S::F2Resistance, def.resistance.map_or(-1, |e| i32::from(e as u8)));
        w.set_bool(i, S::F2HasRuleBox, meta.rule_box);
        w.set_bool(i, S::F2IsTera, meta.tera);
        w.set_bool(i, S::F2AbilityUsed, body.ability_used_mask != 0);
        let has_ability = match schema.version {
            crate::SimulationVersion::Legacy => def.ability.is_some()
                || def.trigger.is_some()
                || def.passive != prizeline_core::PassiveEffect::None
                || def.second_passive.is_some()
                || def.hand_bench_condition.is_some(),
            crate::SimulationVersion::V2 => def.has_printed_ability(),
        };
        w.set_bool(i, S::F2AbilityPresent, has_ability);
        w.set_bool(i, S::F2EnteredThisTurn, body.turn_entered == st.turn());
        w.set_bool(i, S::F2HasTool, !body.attached_tools.is_empty());
        w.set_i32(i, S::F2ToolCount, body.attached_tools.len() as i32);
        w.set_i32(i, S::F2EvolutionDepth, body.under_evolutions.len() as i32);
        // Effective HP: printed HP plus Tool / Stadium modifiers in play.
        let max_hp = i32::from(st.effective_hp(spec, slot));
        let dmg = i32::from(body.damage);
        w.set_i32(i, S::F2Hp, (max_hp - dmg).max(0));
        w.set_i32(i, S::F2MaxHp, max_hp);
        w.set(
            i,
            S::F2DamageFrac,
            if max_hp > 0 { f64::from(dmg) / f64::from(max_hp) } else { 0.0 },
        );
        w.set_i32(i, S::F2Damage, dmg);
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
            if pool[k] != 0 {
                w.set_i32(i, field, i32::from(pool[k]));
            }
        }
        // Total includes the trailing any-element (wildcard) entry.
        let total: i32 = pool.iter().map(|&u| i32::from(u)).sum();
        w.set_i32(i, S::F2EnergyTotal, total);
        w.set_i32(i, S::F2RetreatCost, i32::from(retreat_costs[slot]));
        w.set_i32(i, S::F2PrizeValue, i32::from(meta.prize_value));
        w.set_i32(
            i,
            S::F2AttachedCount,
            (body.attached_energy.len() + body.attached_tools.len()) as i32,
        );
    }

    // F1a.
    for (i, h) in plan.hidden.iter().enumerate() {
        w.set_i32(i, S::F1aCardId, h.ext_id);
        w.set_i32(i, S::F1aParentRow, -1);
        w.set_i32(i, S::F1aZone, h.zone);
        w.set_i32(i, S::F1aOwner, h.owner);
        w.set_i32(i, S::F1aMultiplicity, h.count);
        w.set_bool(i, S::F1aEvidenceBacked, h.evidence);
        w.set_i32(i, S::F1aDeckPosition, i32::from(h.deck_pos));
        // Segment fields describe the native bucket; a named card has none.
        if let Some(bucket) = h.bucket {
            w.set_i32(i, S::F1aSegmentPos, bucket as i32);
            w.set_i32(i, S::F1aSegmentSize, h.count);
        }
    }

    // F1b.
    // Unknown-id eligibility: live opponent discard-zone rows with a known id.
    opp_discard_rows.clear();
    for (i, c) in plan.seen.iter().map(|&k| &cards[k]).enumerate() {
        let meta = vocab.meta(c.r.def_id);
        w.set_i32(i, S::F1bCardId, c.r.ext_id);
        w.set_i32(i, S::F1bParentRow, abs(c.parent.map(|idx| RowRef { fam: Family::F2, idx })));
        w.set_i32(i, S::F1bZone, c.zone);
        w.set_i32(i, S::F1bOwner, c.owner);
        w.set_i32(i, S::F1bMultiplicity, i32::from(c.count));
        w.set_i32(i, S::F1bEvidenceBacked, 1);
        w.set_i32(i, S::F1bSupertype, i32::from(meta.supertype));
        w.set_i32(i, S::F1bTrainerKind, i32::from(meta.trainer_kind));
        w.set_bool(i, S::F1bIsAttachedEnergy, matches!(c.src, CardSrc::Energy(_)));
        w.set_bool(i, S::F1bIsAttachedTool, matches!(c.src, CardSrc::Tool(_)));
        w.set_bool(i, S::F1bIsPreEvolution, matches!(c.src, CardSrc::PreEvo(_)));
        w.set_bool(i, S::F1bIsLost, matches!(c.src, CardSrc::OwnLost | CardSrc::OppLost));
        if meta.energy_provides != 0 {
            for (e, field) in crate::schema::ENERGY_PROVIDES_FIELDS.into_iter().enumerate() {
                w.set_bool(i, field, meta.energy_provides & (1 << e) != 0);
            }
        }
        w.set_bool(i, S::F1bIsAceSpec, meta.ace_spec);
        w.set_i32(i, S::F1bEnergyUnits, i32::from(meta.energy_amount));
        if c.zone == z.discard && c.owner == 1 && c.r.ext_id != 0 {
            opp_discard_rows.push(i);
        }
    }

    // F4.
    let allocation = st.pending_damage_allocation(spec);
    let eligible = d.f4_eligible_col as usize;
    for (i, r) in f4.iter().enumerate() {
        w.set_i32(i, S::F4AttackId, r.attack_id);
        w.set_i32(i, S::F4SrcRow, abs(r.src));
        w.set_i32(i, S::F4TgtRow, abs(r.tgt));
        w.set_i32(i, S::F4Type, r.ty);
        w.set_i32(i, S::F4Area, r.area);
        let selected = allocation.and_then(|(counts, _)| {
            let src = r.src.filter(|src| src.fam == Family::F2)?;
            let slot = bodies[src.idx];
            let local = slot.checked_sub(active_slot(st.allocation_owner(spec)?))?;
            counts.get(local).copied()
        });
        let opt_count = selected.map(i32::from).or(r.count);
        w.set_bool(i, S::F4MaskCount, opt_count.is_some());
        w.set_bool(i, S::F4MaskNumber, r.number.is_some());
        w.set_i32(i, S::F4MaskOrdinal, 1);
        w.set_bool(i, S::F4Selected, selected.is_some_and(|n| n > 0));
        w.set_i32(i, S::F4Count, opt_count.unwrap_or(0));
        w.set_i32(i, S::F4Number, r.number.unwrap_or(0));
        w.set_i32(i, S::F4OptionOrdinal, r.ordinal.unwrap_or(i as i32));
        // Every emitted option is legal by construction.
        w.put(ArrayId::F4Int8, i, eligible, 1.0);
    }

    // F3.
    for (i, r) in f3.iter().enumerate() {
        w.set_i32(i, S::F3AttackId, r.id);
        w.set_i32(i, S::F3AttackOrdinal, r.ordinal as i32);
        w.set_i32(i, S::F3ParentRow, abs(Some(RowRef { fam: Family::F2, idx: r.body })));
        w.set_bool(i, S::F3CostMet, r.cost_met);
    }

    // F5.
    for (i, &(token, owner)) in f5_tokens.iter().enumerate() {
        w.set_i32(i, S::F5Token, token);
        w.set_i32(i, S::F5Owner, owner);
    }
    let remain = st.prompt_remaining_damage_counters(spec);
    let sel = SelectionFields {
        select_type: code.select_type,
        context: code.context,
        effect: effect_ext,
        card: context_card_ext,
        valid_type: true,
        valid_context: true,
        valid_effect: effect_ext != 0,
        valid_card: context_card_ext != 0,
        remain_damage: remain.map_or(0, i32::from),
        valid_remain_damage: remain.is_some(),
    };
    let flags = st.seat_flags(viewer);
    let bench_count = |seat: Seat| {
        (0..st.bench_limit(seat) as usize)
            .filter(|&k| vis.board[bench_slot(seat, k)].is_some())
            .count() as i32
    };
    let mull = st.mulligan_counts();
    // READOUT.
    let r = 0;
    w.set_i32(r, S::ReadoutPhase, i32::from(st.phase() as u8));
    w.set_bool(r, S::ReadoutChooserIsSelf, st.chooser() == viewer);
    w.set_bool(r, S::ReadoutActiveIsSelf, st.active_seat() == viewer);
    if let Some(index) = dv.dec_idx {
        w.set(r, S::ReadoutDecisionIndex, f64::from(index));
    }
    // PRIZE_RACE.
    let r = 1;
    let board_prize_stats = |seat: Seat| -> (i32, f64) {
        let mut total_prize = 0u32;
        let mut n_creatures = 0u32;
        let mut n_single = 0u32;
        for &slot in bodies {
            if prizeline_core::state::slot_owner(slot) != seat {
                continue;
            }
            let body = body_at(vis, slot);
            if let Some(root) = body.root {
                let pv = u32::from(vocab.meta(root.def_id).prize_value);
                total_prize += pv;
                n_creatures += 1;
                if pv == 1 {
                    n_single += 1;
                }
            }
        }
        let frac = if n_creatures > 0 {
            f64::from(n_single) / f64::from(n_creatures)
        } else {
            0.0
        };
        (total_prize as i32, frac)
    };
    let (own_bpv, own_1pf) = board_prize_stats(viewer);
    let (opp_bpv, opp_1pf) = board_prize_stats(opp);
    let starting_prizes = spec.format.prizes_per_seat;
    w.set_i32(r, S::OwnPrizesLeft, i32::from(vis.own_prizes_len));
    w.set_i32(r, S::OppPrizesLeft, i32::from(vis.opp_prizes_len));
    w.set_i32(r, S::OwnPrizesTaken, i32::from(starting_prizes.saturating_sub(vis.own_prizes_len)));
    w.set_i32(r, S::OppPrizesTaken, i32::from(starting_prizes.saturating_sub(vis.opp_prizes_len)));
    w.set_i32(r, S::OwnBoardPrizeValue, own_bpv);
    w.set_i32(r, S::OppBoardPrizeValue, opp_bpv);
    w.set(r, S::OwnSinglePrizeFrac, own_1pf);
    w.set(r, S::OppSinglePrizeFrac, opp_1pf);
    // TURN_STATE.
    let r = 2;
    w.set_i32(r, S::TurnNumber, i32::from(st.turn()));
    w.set_bool(r, S::TurnFirstPlayer, st.first_seat() == viewer);
    w.set_i32(r, S::TurnOwnBenchCount, bench_count(viewer));
    w.set_i32(r, S::TurnOppBenchCount, bench_count(opp));
    w.set_i32(
        r,
        S::TurnOwnDeckSize,
        (usize::from(vis.own_deck_len) + plan.moved_look_count) as i32,
    );
    w.set_i32(r, S::TurnOwnHandSize, vis.own_hand.len() as i32);
    w.set_i32(r, S::TurnOwnDiscardSize, vis.own_discard.len() as i32);
    w.set_bool(r, S::EnergyAttachedThisTurn, flags & SEAT_FLAG_ENERGY_ATTACHED != 0);
    w.set_bool(r, S::SupporterPlayedThisTurn, flags & SEAT_FLAG_SUPPORTER_PLAYED != 0);
    w.set_bool(r, S::RetreatedThisTurn, flags & SEAT_FLAG_RETREATED != 0);
    w.set_bool(r, S::StadiumPlayedThisTurn, flags & SEAT_FLAG_STADIUM_PLAYED != 0);
    w.set_bool(r, S::KoDuringOppLastTurn, flags & SEAT_FLAG_KO_DURING_OPP_LAST_TURN != 0);
    if let Some((stadium, _)) = vis.stadium {
        w.set_i32(r, S::StadiumExtId, stadium.ext_id);
    }
    // SELECTION.
    let r = SELECTION_ROW;
    for (field, v, valid) in [
        (S::SelectType, sel.select_type, sel.valid_type),
        (S::SelectContext, sel.context, sel.valid_context),
        (S::SelectContextCard, sel.card, sel.valid_card),
        (S::SelectEffectExtId, sel.effect, sel.valid_effect),
        (S::RemainDamageCounter, sel.remain_damage, sel.valid_remain_damage),
    ] {
        // Invalid fields stay zero with a zero validity bit.
        if valid {
            w.set_i32(r, field, v);
        }
    }
    let (sel_min, sel_max, sel_selected, sel_ordered) = st
        .prompt_selection_bounds(spec)
        .unwrap_or((u8::from(!dv.map.can_submit()), 1, 0, false));
    let looking_count = plan
        .seen
        .iter()
        .filter(|&&k| cards[k].zone == z.looking && cards[k].owner == 0)
        .count();
    w.set_i32(r, S::SelectMin, i32::from(sel_min));
    w.set_i32(r, S::SelectMax, i32::from(sel_max));
    w.set_i32(r, S::SelectOptionCount, dv.map.options.len() as i32);
    w.set_i32(r, S::SelectSelectedCount, i32::from(sel_selected));
    w.set_i32(r, S::SelectMinRemaining, i32::from(sel_min.saturating_sub(sel_selected)));
    w.set_i32(r, S::SelectMaxRemaining, i32::from(sel_max.saturating_sub(sel_selected)));
    w.set_bool(r, S::SelectOrdered, sel_ordered);
    w.set_i32(r, S::SelectLookingCount, looking_count as i32);
    // OPPONENT_SUMMARY.
    let r = 4;
    w.set_i32(r, S::OppHandCount, i32::from(vis.opp_hand_len));
    w.set_i32(r, S::OppDeckCount, i32::from(vis.opp_deck_len));
    w.set_i32(r, S::OppDiscardCount, vis.opp_discard.len() as i32);
    w.set_i32(r, S::OppBenchCount, bench_count(opp));
    w.set_i32(r, S::OppSummaryPrizesLeft, i32::from(vis.opp_prizes_len));
    w.set_i32(
        r,
        S::OppUnseen,
        i32::from(vis.opp_hand_len) + i32::from(vis.opp_deck_len) + i32::from(vis.opp_prizes_len),
    );
    w.set_i32(r, S::OppListKnown, 0);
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
        w.set_i32(r, S::PsHandCount, hand as i32);
        w.set_i32(r, S::PsDeckCount, i32::from(deck));
        w.set_i32(r, S::PsDiscardCount, discard as i32);
        w.set_i32(r, S::PsLostCount, lost as i32);
        w.set_i32(r, S::PsPrizesLeft, i32::from(prizes));
        w.set_i32(r, S::PsBenchCount, bench_count(seat));
        w.set_i32(r, S::PsMulliganCount, i32::from(mull[seat as usize]));
    }
    // TURN_HISTORY (row 7) carries only its header: no per-turn history is tracked.
    // RESOLUTION.
    let r = 8;
    if let Some(units) = st.prompt_remaining_energy_units(spec) {
        w.set_i32(r, S::PromptRemainingEnergyUnits, i32::from(units));
    }
    if let Some((kind, src, dst)) = st.pending_hit(spec) {
        w.set_i32(r, S::PromptHitCoin, i32::from(kind as u8));
        w.set_i32(r, S::PromptSrcSlot, abs(body_ref(usize::from(src))));
        w.set_i32(r, S::PromptDstSlot, abs(body_ref(usize::from(dst))));
    }
    if let Some(rounds) = vis.group_rounds_left {
        w.set_i32(r, S::PromptSealedRounds, i32::from(rounds));
    }
    if let Some(species) = st.announced_species(spec) {
        w.set_i32(r, S::PromptAnnouncedSpecies, i32::from(species));
    }
    if let Some(cards) = st.prompt_remaining_energy_cards(spec) {
        w.set_i32(r, S::PromptRemainingEnergyCards, i32::from(cards));
    }
    if let Some([stage, src, dst]) = st.prompt_context(spec) {
        w.set_i32(r, S::PromptSubstage, i32::from(stage));
        if src != prizeline_core::NONE_U8 {
            w.set_i32(r, S::PromptSrcSlot, abs(body_ref(src as usize)));
        }
        if dst != prizeline_core::NONE_U8 {
            w.set_i32(r, S::PromptDstSlot, abs(body_ref(dst as usize)));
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
                let base = row * w.schema.width(g.array_id);
                for &col in &g.col_indices {
                    w.sink.put_zero(g.array_id, base + col as usize);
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
            w.preserve_unless_zeroed(SELECTION_ROW, S::SelectType, (sel.select_type, sel.valid_type));
        (sel.context, sel.valid_context) =
            w.preserve_unless_zeroed(SELECTION_ROW, S::SelectContext, (sel.context, sel.valid_context));
        (sel.card, sel.valid_card) =
            w.preserve_unless_zeroed(SELECTION_ROW, S::SelectContextCard, (sel.card, sel.valid_card));
        (sel.effect, sel.valid_effect) =
            w.preserve_unless_zeroed(SELECTION_ROW, S::SelectEffectExtId, (sel.effect, sel.valid_effect));
        (sel.remain_damage, sel.valid_remain_damage) = w.preserve_unless_zeroed(
            SELECTION_ROW,
            S::RemainDamageCounter,
            (sel.remain_damage, sel.valid_remain_damage),
        );
        let draws = live_mask_draws(dv.key.seed, dv.key.seat, dv.key.dec_idx);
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

    let native_seq_rows =
        (f5_tokens.len() + bodies.len() + hidden.len() + known_top.len() + cards.len() + f4.len()) as u32;
    (w.sink, counts, native_seq_rows)
}
