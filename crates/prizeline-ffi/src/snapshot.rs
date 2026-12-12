//! `prizeline_pool_snapshot_json`: one pool slot as a presentation JSON view
//! (board, hands, piles and the current decision's labelled action columns).
//!
//! This is a spectator export for replays: it shows both seats' hands. The
//! `select.options[].action` indices are the exact policy columns that
//! `prizeline_pool_encode_sync` / `prizeline_pool_step_sync` use for the slot
//! (the configured adapter's map, then the trailing submit column).
use super::*;
use prizeline_core::state::{SEAT_FLAG_ENERGY_ATTACHED, SEAT_FLAG_RETREATED, SEAT_FLAG_SUPPORTER_PLAYED};
use prizeline_core::{
    Action, BoardSlotView, COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED, COND_POISONED,
    CardDefId, Element, MAX_BOARD_SLOTS, MatchSpec, MatchState, Phase, PromptKind, Seat, active_slot,
    deck_pile, discard_pile, hand_pile, prize_pile,
};
use prizeline_env::{AdapterChoice, PoolConfig, SlotSnapshot};
use std::fmt::Write as _;

const DISCARD_RECENT: usize = 5;
const SEATS: [Seat; 2] = [Seat::P0, Seat::P1];

/// # Safety
/// `out_buf` (when non-null) must be writable for `buf_cap` bytes and `out_len`
/// writable for one `u32`, as in the crate-level allocation contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prizeline_pool_snapshot_json(
    pool: *mut c_void,
    slot: u32,
    out_buf: *mut u8,
    buf_cap: u32,
    out_len: *mut u32,
) -> i32 {
    unsafe {
        boundary(|g| {
            POOLS.with(pool, |p| {
                p.reserve(g)?;
                let len_out = g.output(out_len, 1)?;
                let snap = p.env.snapshot_slot(slot as usize)?;
                let json = render(p.env.catalog(), p.env.config(), &snap);
                let bytes = json.as_bytes();
                let n = u32::try_from(bytes.len()).map_err(|_| invalid("snapshot too large"))?;
                len_out.set(n)?;
                if out_buf.is_null() || (buf_cap as usize) < bytes.len() {
                    return Err(Error::BufferTooSmall { req_cap: [0; 6] });
                }
                g.output(out_buf, bytes.len())?.write(bytes)
            })
        })
    }
}

/// The slot's JSON document.
pub(crate) fn render(cards: &CardCatalog, cfg: &PoolConfig, snap: &SlotSnapshot) -> String {
    let st = &snap.state;
    let spec: &MatchSpec = &snap.spec;
    let ctx = Ctx::new(cards, st, spec, snap);
    let mut w = Json::default();
    w.open('{');
    w.key("turn").num(st.turn());
    w.key("firstPlayer").num(st.first_seat() as u8);
    let turn_flags = st.seat_flags(st.active_seat());
    w.key("supporterPlayed").bool(turn_flags & SEAT_FLAG_SUPPORTER_PLAYED != 0);
    w.key("energyAttached").bool(turn_flags & SEAT_FLAG_ENERGY_ATTACHED != 0);
    w.key("retreated").bool(turn_flags & SEAT_FLAG_RETREATED != 0);
    w.key("stadium");
    match ctx.views[0].stadium {
        Some((def, _)) => w.card(ctx.name(def)),
        None => w.null(),
    };
    if spec.defers_trainer_discard() {
        w.key("resolvingTrainer");
        if let Some((def, seat)) = ctx.views[0].resolving_trainer {
            w.open('{');
            w.key("seat").num(seat as u8);
            w.key("name").str(ctx.name(def));
            w.close('}');
        } else {
            w.null();
        }
    }
    w.key("players").open('[');
    for seat in SEATS {
        player(&mut w, &ctx, seat);
    }
    w.close(']');
    w.key("select");
    select(&mut w, &ctx, cfg, snap);
    w.close('}');
    w.0
}

struct Ctx<'a> {
    cards: &'a CardCatalog,
    st: &'a MatchState,
    spec: &'a MatchSpec,
    ext: &'a [i32; prizeline_core::MAX_CARDS],
    /// Each seat's own view: its hand, piles and (face-down setup included) board half.
    views: [prizeline_core::PlayerView; 2],
}

impl<'a> Ctx<'a> {
    fn new(cards: &'a CardCatalog, st: &'a MatchState, spec: &'a MatchSpec, snap: &'a SlotSnapshot) -> Self {
        Self {
            cards,
            st,
            spec,
            ext: &snap.deck_ext_ids,
            views: SEATS.map(|s| st.player_view(spec, s)),
        }
    }
    fn name(&self, def: CardDefId) -> &'a str {
        self.cards.display_name(def)
    }
    /// The owner's view of board `slot` (`None` when empty).
    fn slot(&self, slot: usize) -> Option<&BoardSlotView> {
        let owner = usize::from(slot >= MAX_BOARD_SLOTS / 2);
        self.views[owner].board.get(slot)?.as_ref().filter(|v| v.root_def.is_some())
    }
    fn slot_name(&self, slot: usize) -> &'a str {
        self.slot(slot).and_then(|v| v.root_def).map_or("empty slot", |d| self.name(d))
    }
    /// `"your Active <name>"` / `"opponent's Bench 2 <name>"` relative to `chooser`.
    fn slot_label(&self, slot: usize, chooser: Seat) -> String {
        let half = MAX_BOARD_SLOTS / 2;
        let owner = if slot < half { Seat::P0 } else { Seat::P1 };
        let local = slot - active_slot(owner);
        let whose = if owner == chooser { "" } else { "opponent's " };
        let place = if local == 0 { "Active".to_owned() } else { format!("Bench {local}") };
        format!("{whose}{place} {}", self.slot_name(slot))
    }
    fn pile(&self, pile: usize) -> Vec<CardDefId> {
        self.st
            .ordered_pile_with_ext(self.spec, pile, self.ext)
            .into_iter()
            .map(|(d, _)| d)
            .collect()
    }
}

fn player(w: &mut Json, ctx: &Ctx<'_>, seat: Seat) {
    let active = active_slot(seat);
    w.open('{');
    w.key("active").open('[');
    if ctx.slot(active).is_some() {
        creature(w, ctx, active);
    }
    w.close(']');
    w.key("bench").open('[');
    for slot in active + 1..active + MAX_BOARD_SLOTS / 2 {
        if ctx.slot(slot).is_some() {
            creature(w, ctx, slot);
        }
    }
    w.close(']');
    w.key("hand").open('[');
    for def in ctx.pile(hand_pile(seat)) {
        w.card(ctx.name(def));
    }
    w.close(']');
    w.key("prizes").num(ctx.pile(prize_pile(seat)).len());
    w.key("deckCount").num(ctx.pile(deck_pile(seat)).len());
    let discard = ctx.pile(discard_pile(seat)); // push-back order: oldest first
    w.key("discardCount").num(discard.len());
    w.key("discardTop");
    match discard.last() {
        Some(&d) => w.card(ctx.name(d)),
        None => w.null(),
    };
    w.key("discardRecent").open('[');
    for &d in &discard[discard.len().saturating_sub(DISCARD_RECENT)..] {
        w.str(ctx.name(d));
    }
    w.close(']');
    w.key("status").open('[');
    if let Some(v) = ctx.slot(active) {
        for (bit, name) in [
            (COND_POISONED, "poisoned"),
            (COND_BURNED, "burned"),
            (COND_ASLEEP, "asleep"),
            (COND_PARALYZED, "paralyzed"),
            (COND_CONFUSED, "confused"),
        ] {
            if v.special_conditions & bit != 0 {
                w.str(name);
            }
        }
    }
    w.close(']');
    w.close('}');
}

fn creature(w: &mut Json, ctx: &Ctx<'_>, slot: usize) {
    let v = ctx.slot(slot).expect("occupied slot");
    let max_hp = ctx.st.effective_hp(ctx.spec, slot);
    w.open('{');
    w.key("name").str(ctx.slot_name(slot));
    w.key("hp").num(max_hp.saturating_sub(v.damage));
    w.key("maxHp").num(max_hp);
    w.key("dmg").num(v.damage);
    w.key("energies").open('[');
    for &e in &v.attached_energy {
        w.open('{');
        w.key("name").str(ctx.name(e));
        w.key("key").str(energy_key(ctx.spec.def(e).energy_provides));
        w.close('}');
    }
    w.close(']');
    w.key("tools").open('[');
    for &t in &v.attached_tools {
        w.card(ctx.name(t));
    }
    w.close(']');
    w.key("new").bool(ctx.st.turn() > 0 && v.turn_entered == ctx.st.turn());
    w.close('}');
}

fn energy_key(e: Element) -> &'static str {
    match e {
        Element::Colorless => "colorless",
        Element::Grass => "grass",
        Element::Fire => "fire",
        Element::Water => "water",
        Element::Lightning => "lightning",
        Element::Psychic => "psychic",
        Element::Fighting => "fighting",
        Element::Darkness => "dark",
        Element::Metal => "metal",
        Element::Dragon => "dragon",
    }
}

/// The pool's censoring rule (`step_slot`): a slot past its limits is finished.
fn finished(cfg: &PoolConfig, snap: &SlotSnapshot) -> bool {
    snap.state.outcome().is_some()
        || snap.state.phase() == Phase::Terminal
        || (cfg.decision_limit > 0 && snap.decisions >= cfg.decision_limit)
        || (cfg.max_turns > 0 && snap.state.turn() > cfg.max_turns)
}

fn select(w: &mut Json, ctx: &Ctx<'_>, cfg: &PoolConfig, snap: &SlotSnapshot) {
    w.open('{');
    if finished(cfg, snap) {
        w.key("seat").num(-1);
        w.key("promptType").str("Terminal");
        w.key("promptContext").str("GameOver");
        w.key("options").open('[').close(']');
        w.close('}');
        return;
    }
    let st = ctx.st;
    let chooser = st.chooser();
    // Same construction as the pool's encode (`fill_legal_actions` + adapter map).
    let legal = st.legal_actions(ctx.spec);
    let map = cfg.adapter.build_map_for_state(snap.adapter_state, st, ctx.spec, &legal);
    let kind = st.prompt_kind();
    let (ptype, pctx) = if map.retreat_sub_prompt {
        ("Select", "RetreatChooseBench".to_owned())
    } else if map.opp_energy_flat_prompt {
        ("Select", "DiscardOpponentEnergy".to_owned())
    } else {
        match st.phase() {
            Phase::Main => ("Main", "MainPhase".to_owned()),
            _ if kind == PromptKind::VmConfirmTrigger => ("YesNo", format!("{kind:?}")),
            Phase::SetupChooseActive => ("Select", "SetupActive".to_owned()),
            Phase::SetupChooseBench => ("Select", "SetupBench".to_owned()),
            phase if kind == PromptKind::None => ("Select", format!("{phase:?}")),
            _ => ("Select", format!("{kind:?}")),
        }
    };
    w.key("seat").num(chooser as u8);
    w.key("promptType").str(ptype);
    w.key("promptContext").str(&pctx);
    w.key("options").open('[');
    let yes_no = kind == PromptKind::VmConfirmTrigger;
    let columns = map
        .options
        .iter()
        .map(|&c| choice_label(ctx, chooser, c, yes_no))
        .chain(map.submit.map(|_| format!("Done ({pctx})")));
    for (i, label) in columns.enumerate() {
        w.open('{');
        w.key("action").num(i);
        w.key("label").str(&label);
        w.close('}');
    }
    w.close(']');
    w.close('}');
}

fn choice_label(ctx: &Ctx<'_>, chooser: Seat, choice: AdapterChoice, yes_no: bool) -> String {
    let active = active_slot(chooser);
    match choice {
        AdapterChoice::VirtualRetreat => format!("Retreat {}", ctx.slot_name(active)),
        AdapterChoice::DiscardOppHostEnergy { slot, def_id } => format!(
            "Discard {} from {}",
            ctx.name(def_id),
            ctx.slot_label(usize::from(slot), chooser)
        ),
        AdapterChoice::Native(a) => action_label(ctx, chooser, a, yes_no),
    }
}

fn action_label(ctx: &Ctx<'_>, chooser: Seat, a: Action, yes_no: bool) -> String {
    let at = |slot: u8| ctx.slot_label(usize::from(slot), chooser);
    match a {
        Action::SetupPlaceActive { def_id } => format!("Place {} as Active", ctx.name(def_id)),
        Action::SetupPlaceBench { def_id } => format!("Place {} on Bench", ctx.name(def_id)),
        Action::Done => "Done".to_owned(),
        Action::PlayBasicToBench { def_id } => format!("Bench {}", ctx.name(def_id)),
        Action::Evolve { def_id, slot } => format!("Evolve {} into {}", at(slot), ctx.name(def_id)),
        Action::AttachEnergy { def_id, slot } | Action::AttachTool { def_id, slot } => {
            format!("Attach {} to {}", ctx.name(def_id), at(slot))
        }
        Action::PlayTrainer { def_id } => format!("Play {}", ctx.name(def_id)),
        Action::UseAbility { slot } => format!("Use Ability: {}", at(slot)),
        Action::Retreat { bench_slot } => format!(
            "Retreat {} to {}",
            ctx.slot_name(active_slot(chooser)),
            at(bench_slot)
        ),
        Action::Attack { attack_idx } => {
            let slot = active_slot(chooser);
            let name = ctx.slot_name(slot);
            let dmg = ctx
                .slot(slot)
                .and_then(|v| v.root_def)
                .and_then(|d| ctx.spec.def(d).attacks.get(usize::from(attack_idx)).and_then(Option::as_ref))
                .map_or(0, |atk| atk.base_damage);
            if dmg > 0 {
                format!("Attack {}: {name} ({dmg} dmg)", attack_idx + 1)
            } else {
                format!("Attack {}: {name}", attack_idx + 1)
            }
        }
        Action::EndTurn => "End Turn".to_owned(),
        Action::ChooseSlot { slot } => format!("Choose {}", at(slot)),
        Action::ChooseCardDef { def_id } => format!("Choose {}", ctx.name(def_id)),
        Action::ChooseCount { count } if yes_no => (if count == 0 { "No" } else { "Yes" }).to_owned(),
        Action::ChooseCount { count } => format!("Choose {count}"),
        Action::ChoosePrizeIndex { index } => format!("Take Prize {}", u16::from(index) + 1),
        Action::GuessHp { hp } => format!("Guess {hp} HP"),
        Action::Mulligan => "Mulligan".to_owned(),
        Action::ResolveTrigger { slot, def_id, .. } => {
            format!("Resolve {} ({})", ctx.name(def_id), at(slot))
        }
        Action::ResolveEndEffect { slot, def_id, discard } => format!(
            "{} {} ({})",
            if discard { "Discard" } else { "Keep" },
            ctx.name(def_id),
            at(slot)
        ),
    }
}

/// Minimal streaming JSON writer (std only). Commas are inserted automatically.
#[derive(Default)]
struct Json(String, Vec<bool>);

impl Json {
    /// Separator before a value or key at the current nesting level.
    fn sep(&mut self) {
        if let Some(first) = self.1.last_mut() {
            if !*first {
                self.0.push(',');
            }
            *first = false;
        }
    }
    fn open(&mut self, c: char) -> &mut Self {
        self.value_prefix();
        self.0.push(c);
        self.1.push(true);
        self
    }
    fn close(&mut self, c: char) -> &mut Self {
        self.1.pop();
        self.0.push(c);
        self
    }
    /// A value directly after a key takes no separator (the key placed it).
    fn value_prefix(&mut self) {
        if self.0.ends_with(':') {
            return;
        }
        self.sep();
    }
    fn key(&mut self, k: &str) -> &mut Self {
        self.sep();
        escape(&mut self.0, k);
        self.0.push(':');
        self
    }
    fn str(&mut self, s: &str) -> &mut Self {
        self.value_prefix();
        escape(&mut self.0, s);
        self
    }
    fn num(&mut self, n: impl std::fmt::Display) -> &mut Self {
        self.value_prefix();
        let _ = write!(self.0, "{n}");
        self
    }
    fn bool(&mut self, b: bool) -> &mut Self {
        self.num(b)
    }
    fn null(&mut self) -> &mut Self {
        self.num("null")
    }
    fn card(&mut self, name: &str) -> &mut Self {
        self.open('{');
        self.key("name").str(name);
        self.close('}')
    }
}

pub(crate) fn escape(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}
