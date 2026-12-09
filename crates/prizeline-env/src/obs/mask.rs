//! Served live observation masking: the keyed `(seed, seat, dec_idx)` draws,
//! the SELECTION-token selection-context / damage-budget transform, the
//! unknown-opponent-id pick, and the snapshot-belief row plan that rebases
//! every native F1a / F1b row reference onto the emitted rows.

use crate::schema::{Family, PromptCode};

use super::encode::{CardRow, F4Row, RowRef};

// ---------------------------------------------------------------------------
// Observation mode and keyed live-mask draws.
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// SELECTION-token transform and unknown-id pick.
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Hidden-zone row plan (native vs. served snapshot belief).
// ---------------------------------------------------------------------------

/// A viewer-known card at `position` (1 = top) of a deck, in viewer-relative `owner` terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct KnownTop {
    pub(super) ext_id: i32,
    pub(super) owner: i32,
    pub(super) position: u8,
}

/// One emitted F1a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct HiddenRow {
    pub(super) zone: i32,
    pub(super) owner: i32,
    pub(super) count: i32,
    pub(super) ext_id: i32,
    /// Native bucket index of an anonymous count row (`None`: a named card).
    pub(super) bucket: Option<usize>,
    pub(super) evidence: bool,
    /// Known deck position (1 = top), `0` when not positioned.
    pub(super) deck_pos: u8,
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
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct RowPlan {
    pub(super) hidden: Vec<HiddenRow>,
    /// Emitted F1b rows, as native card-row indices.
    pub(super) seen: Vec<usize>,
    /// Emitted F1a index of each native hidden row (the five buckets followed
    /// by any named rows). A dropped bucket resolves to the last kept row
    /// before it, or `-1` (the row preceding F1a) if none.
    pub(super) hidden_at: Vec<i64>,
    /// Emitted `(family, index)` of each native card row.
    pub(super) seen_at: Vec<(Family, usize)>,
    /// Number of viewer `ZONE_LOOKING` rows moved from F1b to F1a by `top_look`.
    pub(super) moved_look_count: usize,
}

impl RowPlan {
    /// Absolute token row of a native row reference, given the emitted
    /// per-family row offsets.
    pub(super) fn token_row(&self, offset: &[i64; 6], r: RowRef) -> i64 {
        match r.fam {
            Family::F1a => offset[Family::F1a as usize] + self.hidden_at[r.idx],
            Family::F1b => {
                let (fam, idx) = self.seen_at[r.idx];
                offset[fam as usize] + idx as i64
            }
            fam => offset[fam as usize] + r.idx as i64,
        }
    }

    fn reset(&mut self) {
        self.hidden.clear();
        self.seen.clear();
        self.hidden_at.clear();
        self.seen_at.clear();
        self.moved_look_count = 0;
    }

    /// Native layout: all five buckets, then the named known deck tops in order, every
    /// card row, identity maps.
    pub(super) fn fill_native(
        &mut self,
        hidden: &[(i32, i32, u8); 5],
        known: &[KnownTop],
        deck_zone: i32,
        n_cards: usize,
    ) {
        self.reset();
        self.hidden.extend(hidden.iter().enumerate().map(|(i, &(zone, owner, count))| HiddenRow {
            zone,
            owner,
            count: i32::from(count),
            ext_id: 0,
            bucket: Some(i),
            evidence: false,
            deck_pos: 0,
        }));
        self.hidden.extend(known.iter().map(|k| HiddenRow::known_top(k, deck_zone)));
        self.seen.extend(0..n_cards);
        self.hidden_at.extend(0..(hidden.len() + known.len()) as i64);
        self.seen_at.extend((0..n_cards).map(|i| (Family::F1b, i)));
    }

    /// Served snapshot-belief layout over the native rows: empty buckets are
    /// dropped and the survivors become evidence-backed anonymous counts. On a
    /// top-deck look (`cards` yields `(ext_id, to_deck)` per native card row,
    /// `to_deck` marking the viewer's own looking rows) those cards leave F1b
    /// and follow the buckets as named own-deck rows.
    pub(super) fn fill_snapshot(
        &mut self,
        hidden: &[(i32, i32, u8); 5],
        known: &[KnownTop],
        cards: impl Iterator<Item = (i32, bool)>,
        deck_zone: i32,
    ) {
        self.reset();
        for (i, &(zone, owner, count)) in hidden.iter().enumerate() {
            if count > 0 {
                self.hidden.push(HiddenRow {
                    zone,
                    owner,
                    count: i32::from(count),
                    ext_id: 0,
                    bucket: Some(i),
                    evidence: true,
                    deck_pos: 0,
                });
            }
            self.hidden_at.push(self.hidden.len() as i64 - 1);
        }
        for k in known {
            self.hidden_at.push(self.hidden.len() as i64);
            self.hidden.push(HiddenRow::known_top(k, deck_zone));
        }
        for (i, (ext_id, named)) in cards.enumerate() {
            if named {
                self.seen_at.push((Family::F1a, self.hidden.len()));
                self.hidden.push(HiddenRow {
                    zone: deck_zone,
                    owner: 0,
                    count: 1,
                    ext_id,
                    bucket: None,
                    evidence: true,
                    deck_pos: 0,
                });
                self.moved_look_count += 1;
            } else {
                self.seen_at.push((Family::F1b, self.seen.len()));
                self.seen.push(i);
            }
        }
    }

    #[cfg(test)]
    pub(super) fn native(hidden: &[(i32, i32, u8); 5], known: &[KnownTop], deck_zone: i32, n_cards: usize) -> Self {
        let mut plan = Self::default();
        plan.fill_native(hidden, known, deck_zone, n_cards);
        plan
    }

    #[cfg(test)]
    pub(super) fn snapshot(
        hidden: &[(i32, i32, u8); 5],
        known: &[KnownTop],
        card_ext: &[i32],
        to_deck: &[bool],
        deck_zone: i32,
    ) -> Self {
        let mut plan = Self::default();
        plan.fill_snapshot(hidden, known, card_ext.iter().copied().zip(to_deck.iter().copied()), deck_zone);
        plan
    }
}

/// Served snapshot belief over one decision's native rows. A top-deck look of
/// the recon directive (some option offers one of the viewer's own looking
/// cards) returns those cards to the deck: their options move to the deck area
/// and the rows become named own-deck cards. The reference also adjusts two
/// numeric cells this schema names no field for (the selection's looking count
/// and the turn state's own-deck size); those stay native.
#[cfg(test)]
pub(super) fn snapshot_plan(
    d: &crate::SchemaDescriptor,
    code: PromptCode,
    effect_ext: i32,
    hidden: &[(i32, i32, u8); 5],
    known: &[KnownTop],
    cards: &[CardRow],
    f4: &mut [F4Row],
) -> RowPlan {
    let mut plan = RowPlan::default();
    fill_snapshot_plan(d, code, effect_ext, hidden, known, cards, f4, &mut plan);
    plan
}

/// `snapshot_plan` into a reusable `plan`.
#[allow(clippy::too_many_arguments)]
pub(super) fn fill_snapshot_plan(
    d: &crate::SchemaDescriptor,
    code: PromptCode,
    effect_ext: i32,
    hidden: &[(i32, i32, u8); 5],
    known: &[KnownTop],
    cards: &[CardRow],
    f4: &mut [F4Row],
    plan: &mut RowPlan,
) {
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
    let fetch_ov = d.overrides.energy_fetch_attach_ext_id;
    if code.context == d.selection_contexts.attach_target
        && fetch_ov >= 0
        && effect_ext != 0
        && effect_ext == fetch_ov
        && !known.is_empty()
    {
        // Attach-target stage of energy-fetch-and-attach: rewrite board-target
        // card options into attach options referencing the named deck card row.
        let attach_ref = RowRef {
            fam: Family::F1a,
            idx: hidden.len() + known.len() - 1,
        };
        for r in f4.iter_mut() {
            if r.ty == d.f4_types.card
                && (r.area == d.area_codes.active || r.area == d.area_codes.bench)
            {
                r.tgt = r.src;
                r.src = Some(attach_ref);
                r.ty = d.f4_types.attach;
                r.area = d.area_codes.deck;
            }
        }
    }
    plan.fill_snapshot(
        hidden,
        known,
        cards.iter().map(|c| (c.r.ext_id, top_look && own_looking(c))),
        d.zone_codes.deck,
    );
}
