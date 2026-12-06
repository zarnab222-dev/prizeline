use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use prizeline_core::{
    CardDef, CardDefId, Element, EnergyKind, FormatConfig, MatchOutcome, MatchSpec, MatchState,
    RngDomain, Seat, Stage, StepOutcome, Supertype, keyed_u64,
};

const USAGE: &str = "soak [--corpus standard-all|worlds2026] [--games N] [--threads W] [--seed U64] [--decision-limit D] [--verify-every K] [--noninterference-every M]";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Corpus {
    StandardAll,
    Worlds2026,
}

struct Options {
    corpus: Corpus,
    games: u64,
    threads: usize,
    seed: u64,
    decision_limit: u32,
    verify_every: u32,
    noninterference_every: u64,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut opts = Self {
            corpus: Corpus::StandardAll,
            games: 1_000_000,
            threads: 12,
            seed: 20261206,
            decision_limit: 512,
            verify_every: 32,
            noninterference_every: 1_000,
        };
        while let Some(flag) = args.next() {
            let val = args
                .next()
                .ok_or_else(|| format!("missing value for {flag}\n{USAGE}"))?;
            let invalid = || format!("invalid argument {flag} {val}\n{USAGE}");
            match flag.as_str() {
                "--corpus" if val == "standard-all" => opts.corpus = Corpus::StandardAll,
                "--corpus" if val == "worlds2026" => opts.corpus = Corpus::Worlds2026,
                "--games" => opts.games = val.parse().map_err(|_| invalid())?,
                "--threads" => opts.threads = val.parse().map_err(|_| invalid())?,
                "--seed" => opts.seed = val.parse().map_err(|_| invalid())?,
                "--decision-limit" => opts.decision_limit = val.parse().map_err(|_| invalid())?,
                "--verify-every" => opts.verify_every = val.parse().map_err(|_| invalid())?,
                "--noninterference-every" => {
                    opts.noninterference_every = val.parse().map_err(|_| invalid())?
                }
                _ => return Err(invalid()),
            }
        }
        if opts.games == 0 || opts.threads == 0 || opts.decision_limit == 0 {
            return Err(format!(
                "games, threads, and decision-limit must be positive\n{USAGE}"
            ));
        }
        Ok(opts)
    }
}

#[derive(Default)]
struct WorkerStats {
    games: u64,
    decisions: u64,
    chance_steps: u64,
    invariant_checks: u64,
    noninterference_checks: u64,
    p0_wins: u64,
    p1_wins: u64,
    draws: u64,
    sudden_death: u64,
    decision_capped: u64,
    trace_xor: u64,
    seen_defs: Vec<bool>,
}

impl WorkerStats {
    fn new(pool_len: usize) -> Self {
        Self {
            seen_defs: vec![false; pool_len],
            ..Self::default()
        }
    }

    fn merge(&mut self, other: Self) {
        self.games += other.games;
        self.decisions += other.decisions;
        self.chance_steps += other.chance_steps;
        self.invariant_checks += other.invariant_checks;
        self.noninterference_checks += other.noninterference_checks;
        self.p0_wins += other.p0_wins;
        self.p1_wins += other.p1_wins;
        self.draws += other.draws;
        self.sudden_death += other.sudden_death;
        self.decision_capped += other.decision_capped;
        self.trace_xor ^= other.trace_xor;
        for (dst, src) in self.seen_defs.iter_mut().zip(other.seen_defs) {
            *dst |= src;
        }
    }
}

struct DeckBuilder<'a> {
    defs: &'a [CardDef],
    cards: Vec<CardDefId>,
    species_counts: BTreeMap<u16, u8>,
    has_ace_spec: bool,
    has_basic: bool,
    needed_elements: BTreeSet<u8>,
}

impl<'a> DeckBuilder<'a> {
    fn new(defs: &'a [CardDef]) -> Self {
        Self {
            defs,
            cards: Vec::with_capacity(60),
            species_counts: BTreeMap::new(),
            has_ace_spec: false,
            has_basic: false,
            needed_elements: BTreeSet::new(),
        }
    }

    fn can_add(&self, id: CardDefId, copies: u8) -> bool {
        if self.cards.len() + usize::from(copies) > 46 {
            return false;
        }
        let def = &self.defs[usize::from(id.0)];
        if def.is_ace_spec && (self.has_ace_spec || copies > 1) {
            return false;
        }
        if def.energy_kind == Some(EnergyKind::Basic) {
            return true;
        }
        let cur = self
            .species_counts
            .get(&def.species_id)
            .copied()
            .unwrap_or(0);
        cur + copies <= 4
    }

    fn add(&mut self, id: CardDefId, copies: u8) {
        let def = &self.defs[usize::from(id.0)];
        if def.is_ace_spec {
            self.has_ace_spec = true;
        }
        if def.is_basic_creature() {
            self.has_basic = true;
        }
        if def.energy_kind != Some(EnergyKind::Basic) {
            *self.species_counts.entry(def.species_id).or_insert(0) += copies;
        }
        if def.supertype == Supertype::Creature {
            if def.element != Element::Colorless && def.element != Element::Dragon {
                self.needed_elements.insert(def.element as u8);
            }
            for atk in def.attacks.into_iter().flatten() {
                for (elem, count) in atk.cost.specific {
                    if count > 0 && elem != Element::Colorless && elem != Element::Dragon {
                        self.needed_elements.insert(elem as u8);
                    }
                }
            }
        }
        for _ in 0..copies {
            self.cards.push(id);
        }
    }

    fn finalize(
        mut self,
        basic_energies: &BTreeMap<u8, CardDefId>,
        fallback_basic: CardDefId,
    ) -> Vec<CardDefId> {
        if !self.has_basic {
            self.add(fallback_basic, 4);
        }
        let mut energy_cycle: Vec<CardDefId> = self
            .needed_elements
            .iter()
            .filter_map(|e| basic_energies.get(e).copied())
            .collect();
        if energy_cycle.is_empty() {
            energy_cycle.extend(basic_energies.values().copied());
        }
        let mut idx = 0usize;
        while self.cards.len() < 60 {
            self.cards.push(energy_cycle[idx % energy_cycle.len()]);
            idx += 1;
        }
        self.cards
    }
}

fn ancestor_chain(defs: &[CardDef], id: CardDefId) -> Vec<CardDefId> {
    let mut chain = vec![id];
    let mut cur = &defs[usize::from(id.0)];
    for _ in 0..2 {
        let Some(parent_species) = cur.evolves_from_species else {
            break;
        };
        if let Some(parent) = defs.iter().find(|d| d.species_id == parent_species) {
            if !chain.contains(&parent.id) {
                chain.push(parent.id);
            }
            cur = parent;
        } else {
            break;
        }
    }
    chain.reverse();
    chain
}

fn build_standard_corpus(
    defs: &[CardDef],
    worlds_pair: (Vec<CardDefId>, Vec<CardDefId>),
) -> Result<(Vec<Vec<CardDefId>>, usize), String> {
    let mut basic_energies: BTreeMap<u8, CardDefId> = BTreeMap::new();
    let mut fallback_basic: Option<CardDefId> = None;
    let mut required_cards: Vec<CardDefId> = Vec::new();

    for def in defs {
        if def.energy_kind == Some(EnergyKind::Basic) {
            basic_energies.entry(def.element as u8).or_insert(def.id);
        } else {
            if fallback_basic.is_none() && def.is_basic_creature() {
                fallback_basic = Some(def.id);
            }
            required_cards.push(def.id);
        }
    }
    let fallback_basic =
        fallback_basic.ok_or_else(|| "standard pool has no basic creature".to_owned())?;
    if basic_energies.is_empty() {
        return Err("standard pool has no basic energy".to_owned());
    }

    // Place Stage 2 lines first, then Stage 1, then Basics, then Trainers/Special Energies
    // so evolution lines stay together and ACE SPECs naturally separate across decks.
    required_cards.sort_by_key(|&id| {
        let d = &defs[usize::from(id.0)];
        let bucket = match (d.supertype, d.stage, d.is_ace_spec) {
            (_, _, true) => 0u8,
            (Supertype::Creature, Some(Stage::Stage2), false) => 1,
            (Supertype::Creature, Some(Stage::Stage1), false) => 2,
            (Supertype::Creature, Some(Stage::Basic), false) => 3,
            (Supertype::Energy, _, false) => 4,
            _ => 5,
        };
        (bucket, id.0)
    });

    let mut builders: Vec<DeckBuilder<'_>> = Vec::new();
    for id in required_cards {
        let chain = ancestor_chain(defs, id);
        let mut placed = false;
        for builder in &mut builders {
            let mut needed: Vec<(CardDefId, u8)> = Vec::new();
            let mut ok = true;
            for &cid in &chain {
                let cdef = &defs[usize::from(cid.0)];
                let copies: u8 = if cdef.is_ace_spec { 1 } else { 2 };
                let existing = builder.cards.iter().filter(|&&x| x == cid).count() as u8;
                let delta = copies.saturating_sub(existing);
                if delta > 0 {
                    if !builder.can_add(cid, delta) {
                        ok = false;
                        break;
                    }
                    needed.push((cid, delta));
                }
            }
            let extra_cards: usize = needed.iter().map(|&(_, n)| usize::from(n)).sum();
            let extra_ace = needed
                .iter()
                .filter(|&&(cid, _)| defs[usize::from(cid.0)].is_ace_spec)
                .count();
            if ok
                && builder.cards.len() + extra_cards <= 46
                && (!builder.has_ace_spec || extra_ace == 0)
                && extra_ace <= 1
            {
                for (cid, delta) in needed {
                    builder.add(cid, delta);
                }
                placed = true;
                break;
            }
        }
        if !placed {
            let mut builder = DeckBuilder::new(defs);
            for cid in chain {
                let copies = if defs[usize::from(cid.0)].is_ace_spec {
                    1
                } else {
                    2
                };
                if builder.can_add(cid, copies) {
                    builder.add(cid, copies);
                }
            }
            builders.push(builder);
        }
    }

    // Ensure every Basic Energy def is explicitly represented in at least one deck.
    let mut decks: Vec<Vec<CardDefId>> = Vec::with_capacity(builders.len() + 2);
    decks.push(worlds_pair.0);
    decks.push(worlds_pair.1);

    let mut all_basic_energy_defs: Vec<CardDefId> = defs
        .iter()
        .filter(|d| d.energy_kind == Some(EnergyKind::Basic))
        .map(|d| d.id)
        .collect();
    for (idx, mut builder) in builders.into_iter().enumerate() {
        if let Some(extra_e) = all_basic_energy_defs.get(idx).copied() {
            builder.add(extra_e, 2);
        }
        decks.push(builder.finalize(&basic_energies, fallback_basic));
    }
    // If there were more basic energy defs than synthesized decks, tuck the remaining ones into a final deck.
    if all_basic_energy_defs.len() > decks.len().saturating_sub(2) {
        let mut builder = DeckBuilder::new(defs);
        builder.add(fallback_basic, 4);
        for e in all_basic_energy_defs.drain(decks.len().saturating_sub(2)..) {
            if builder.cards.len() < 46 {
                builder.add(e, 2);
            }
        }
        decks.push(builder.finalize(&basic_energies, fallback_basic));
    }

    let mut covered = BTreeSet::new();
    for d in &decks {
        if d.len() != 60 {
            return Err(format!("synthesized deck length {} != 60", d.len()));
        }
        for &id in d {
            covered.insert(id);
        }
    }
    Ok((decks, covered.len()))
}

fn check_noninterference(
    state: &MatchState,
    spec: &MatchSpec,
    seed: u64,
    ep: u64,
    dec: u32,
) -> Result<(), String> {
    let chooser = state.chooser();
    let legal_orig = state.legal_actions(spec);
    for viewer in [Seat::P0, Seat::P1] {
        let perm_seed = keyed_u64(
            seed ^ 0x9e37_79b9_7f4a_7c15,
            ep,
            RngDomain::DrawChoice,
            u64::from(dec) * 2 + u64::from(viewer as u8),
        );
        let perm = state.clone_with_permuted_hidden(spec, viewer, perm_seed);
        perm.verify_invariants()
            .map_err(|e| format!("ep={ep} dec={dec} viewer={viewer:?} permuted invariant: {e:?}"))?;
        let orig_view = state.player_view(spec, viewer);
        let perm_view = perm.player_view(spec, viewer);
        if orig_view != perm_view {
            return Err(format!(
                "ep={ep} dec={dec} viewer={viewer:?} noninterference PlayerView mismatch"
            ));
        }
        if viewer == chooser {
            let legal_perm = perm.legal_actions(spec);
            if legal_orig != legal_perm {
                return Err(format!(
                    "ep={ep} dec={dec} viewer={viewer:?} noninterference legal_actions mismatch"
                ));
            }
        }
    }
    Ok(())
}

fn record_visible_defs(state: &MatchState, spec: &MatchSpec, seen: &mut [bool]) {
    for seat in [Seat::P0, Seat::P1] {
        let view = state.player_view(spec, seat);
        for id in view.own_hand.iter().chain(&view.own_discard) {
            if let Some(slot) = seen.get_mut(usize::from(id.0)) {
                *slot = true;
            }
        }
        if let Some((st, _)) = view.stadium
            && let Some(slot) = seen.get_mut(usize::from(st.0))
        {
            *slot = true;
        }
        for bs in view.board.iter().flatten() {
            if let Some(r) = bs.root_def
                && let Some(slot) = seen.get_mut(usize::from(r.0))
            {
                *slot = true;
            }
            for id in bs
                .under_evolutions
                .iter()
                .chain(&bs.attached_energy)
                .chain(&bs.attached_tools)
            {
                if let Some(slot) = seen.get_mut(usize::from(id.0)) {
                    *slot = true;
                }
            }
        }
    }
}

fn should_check_noninterference(ep: u64, every: u64) -> bool {
    if every == 0 {
        return false;
    }
    if every.is_multiple_of(2) {
        ep % every == ((ep / every) & 1)
    } else {
        ep.is_multiple_of(every)
    }
}

fn run_episode(
    spec: &MatchSpec,
    seed: u64,
    ep: u64,
    opts: &Options,
    stats: &mut WorkerStats,
) -> Result<(), String> {
    let first_seat = if ep & 1 == 0 { Seat::P0 } else { Seat::P1 };
    let mut state = MatchState::new_initial(spec, seed, ep, first_seat);
    let mut step = state.advance(spec);
    let mut dec = 0u32;
    let mut ep_chance_steps = 0u64;
    let check_ni_this_game = should_check_noninterference(ep, opts.noninterference_every);

    loop {
        match step {
            StepOutcome::Terminal { outcome } => {
                state
                    .verify_invariants()
                    .map_err(|e| format!("ep={ep} terminal invariant error: {e:?}"))?;
                stats.invariant_checks += 1;
                if check_ni_this_game {
                    record_visible_defs(&state, spec, &mut stats.seen_defs);
                }
                match outcome {
                    MatchOutcome::Winner(Seat::P0) => stats.p0_wins += 1,
                    MatchOutcome::Winner(Seat::P1) => stats.p1_wins += 1,
                    MatchOutcome::Draw => stats.draws += 1,
                    MatchOutcome::SuddenDeathTiebreak => stats.sudden_death += 1,
                }
                stats.trace_xor ^= keyed_u64(
                    seed,
                    ep,
                    RngDomain::DrawChoice,
                    (u64::from(dec) << 8) ^ u64::from(state.turn()),
                );
                stats.games += 1;
                return Ok(());
            }
            StepOutcome::Chance { spec: chance_spec, outcomes } => {
                let idx = if outcomes <= 1 {
                    0
                } else {
                    (keyed_u64(
                        seed,
                        ep,
                        RngDomain::DrawChoice,
                        (u64::from(dec) << 16) ^ ep_chance_steps,
                    ) % u64::from(outcomes)) as u16
                };
                let check_shuffle_ni = check_ni_this_game
                    && outcomes == 1
                    && matches!(chance_spec, prizeline_core::ChanceSpec::MacroShuffle { .. });
                let mut shuffle_perms = if check_shuffle_ni {
                    Some([Seat::P0, Seat::P1].map(|viewer| {
                        let perm_seed = keyed_u64(
                            seed ^ 0x55aa_55aa_9e37_79b9,
                            ep,
                            RngDomain::DrawChoice,
                            (u64::from(dec) << 16) ^ (ep_chance_steps * 2 + u64::from(viewer as u8)),
                        );
                        (viewer, state.clone_with_permuted_hidden(spec, viewer, perm_seed))
                    }))
                } else {
                    None
                };
                step = state
                    .apply_chance(spec, idx)
                    .map_err(|e| format!("ep={ep} dec={dec} chance error: {e:?}"))?;
                if let Some(perms) = shuffle_perms.as_mut() {
                    for (viewer, perm) in perms.iter_mut() {
                        perm.apply_chance(spec, idx)
                            .map_err(|e| format!("ep={ep} dec={dec} shuffle perm chance error: {e:?}"))?;
                        perm.verify_invariants()
                            .map_err(|e| format!("ep={ep} dec={dec} shuffle perm invariant error: {e:?}"))?;
                        let a = state.player_view(spec, *viewer);
                        let b = perm.player_view(spec, *viewer);
                        let opp_idx = viewer.opponent() as usize;
                        if (
                            &a.phase,
                            &a.prompt_kind,
                            &a.opp_hand_len,
                            &a.opp_revealed_hand,
                            &a.opp_deck_len,
                            &a.opp_deck_known_top,
                            &a.opp_deck_known_bottom_groups,
                            &a.known_prizes[opp_idx],
                            &a.known_prize_groups[opp_idx],
                            &a.public_events,
                            &a.board,
                        ) != (
                            &b.phase,
                            &b.prompt_kind,
                            &b.opp_hand_len,
                            &b.opp_revealed_hand,
                            &b.opp_deck_len,
                            &b.opp_deck_known_top,
                            &b.opp_deck_known_bottom_groups,
                            &b.known_prizes[opp_idx],
                            &b.known_prize_groups[opp_idx],
                            &b.public_events,
                            &b.board,
                        ) {
                            return Err(format!(
                                "ep={ep} dec={dec} viewer={viewer:?} shuffle-transition leak ({chance_spec:?})"
                            ));
                        }
                        stats.noninterference_checks += 1;
                    }
                }
                ep_chance_steps += 1;
                stats.chance_steps += 1;
            }
            StepOutcome::Decision { .. } => {
                if dec >= opts.decision_limit {
                    state
                        .verify_invariants()
                        .map_err(|e| format!("ep={ep} cap invariant error: {e:?}"))?;
                    stats.invariant_checks += 1;
                    if check_ni_this_game {
                        record_visible_defs(&state, spec, &mut stats.seen_defs);
                    }
                    stats.decision_capped += 1;
                    stats.games += 1;
                    return Ok(());
                }
                if opts.verify_every > 0 && dec.is_multiple_of(opts.verify_every) {
                    state
                        .verify_invariants()
                        .map_err(|e| format!("ep={ep} dec={dec} invariant error: {e:?}"))?;
                    stats.invariant_checks += 1;
                }
                if check_ni_this_game && state.turn() > 0 && dec.is_multiple_of(16) {
                    check_noninterference(&state, spec, seed, ep, dec)?;
                    stats.noninterference_checks += 1;
                    record_visible_defs(&state, spec, &mut stats.seen_defs);
                }
                let legal = state.legal_actions(spec);
                if legal.is_empty() {
                    return Err(format!("ep={ep} dec={dec} zero legal actions in non-terminal"));
                }
                let pick = (keyed_u64(seed, ep, RngDomain::DrawChoice, u64::from(dec))
                    % legal.len() as u64) as usize;
                step = state
                    .apply_action(spec, legal.as_slice()[pick])
                    .map_err(|e| format!("ep={ep} dec={dec} apply_action error: {e:?}"))?;
                dec += 1;
                stats.decisions += 1;
            }
        }
    }
}

pub fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let opts = Options::parse(args)?;
    let report = execute(&opts)?;
    println!("{report}");
    Ok(())
}

fn execute(opts: &Options) -> Result<String, String> {
    let (worlds_spec, _) =
        prizeline_cards_standard::worlds_2026::try_build_worlds_2026_match_spec()
            .map_err(|e| e.to_string())?;
    let pool = prizeline_cards_standard::compile_standard_card_pool().map_err(|e| e.to_string())?;
    let pool_defs = pool.card_defs.len();
    let worlds_p0 = worlds_spec.card_to_def[..60].to_vec();
    let worlds_p1 = worlds_spec.card_to_def[60..120].to_vec();

    let (decks, covered_defs) = match opts.corpus {
        Corpus::Worlds2026 => {
            let mut cov = BTreeSet::new();
            cov.extend(worlds_p0.iter().copied());
            cov.extend(worlds_p1.iter().copied());
            (vec![worlds_p0, worlds_p1], cov.len())
        }
        Corpus::StandardAll => build_standard_corpus(&pool.card_defs, (worlds_p0, worlds_p1))?,
    };

    // Pre-build MatchSpecs for round-robin deck pairs (worlds pair + cyclic neighbors & cross-pairs).
    let mut specs: Vec<MatchSpec> = Vec::new();
    let n = decks.len();
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    if n >= 2 {
        pairs.push((0, 1));
    }
    for i in 0..n {
        let j = (i + 1) % n;
        if !(i == 0 && j == 1) {
            pairs.push((i, j));
        }
        if n > 3 {
            let k = (i + n / 2) % n;
            if k != i && k != j {
                pairs.push((i, k));
            }
        }
    }
    for (a, b) in pairs {
        let spec = MatchSpec::with_predicates(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs.clone(),
            pool.programs.clone(),
            pool.predicates.clone(),
            &decks[a],
            &decks[b],
        )
        .map_err(|e| format!("corpus pair ({a}, {b}) admission error: {e:?}"))?;
        specs.push(spec);
    }

    let start = Instant::now();
    let threads = opts.threads.min(opts.games as usize).max(1);
    let chunk = opts.games.div_ceil(threads as u64);
    let specs_ref = &specs;

    let worker_results: Vec<Result<WorkerStats, String>> = std::thread::scope(|s| {
        let mut handles = Vec::with_capacity(threads);
        for tid in 0..threads {
            let lo = tid as u64 * chunk;
            let hi = ((tid as u64 + 1) * chunk).min(opts.games);
            handles.push(s.spawn(move || {
                let mut local = WorkerStats::new(pool_defs);
                for ep in lo..hi {
                    let pair_idx = (keyed_u64(opts.seed ^ 0x517c_c1b7_2722_0a95, ep, RngDomain::DrawChoice, 0)
                        as usize)
                        % specs_ref.len();
                    let spec = &specs_ref[pair_idx];
                    run_episode(spec, opts.seed, ep, opts, &mut local)?;
                }
                Ok(local)
            }));
        }
        handles
            .into_iter()
            .map(|h| h.join().map_err(|_| "soak worker thread panicked".to_owned())?)
            .collect()
    });

    let mut total = WorkerStats::new(pool_defs);
    for res in worker_results {
        total.merge(res?);
    }
    let elapsed = start.elapsed().as_secs_f64();
    let exercised_defs = total.seen_defs.iter().filter(|&&b| b).count();
    let corpus_name = match opts.corpus {
        Corpus::StandardAll => "standard-all",
        Corpus::Worlds2026 => "worlds2026",
    };
    let git_field = option_env!("PRIZELINE_GIT_REV")
        .filter(|rev| (7..=64).contains(&rev.len()) && rev.bytes().all(|c| c.is_ascii_hexdigit()))
        .map(|rev| format!(r#""git_rev":"{rev}","#))
        .unwrap_or_default();

    Ok(format!(
        concat!(
            "{{{}\"ruleset\":\"{:?}\",\"corpus\":\"{}\",\"pool_defs\":{},\"corpus_decks\":{},\"corpus_pairs\":{},\"corpus_covered_defs\":{},\"exercised_defs\":{},",
            "\"games\":{},\"threads\":{},\"seed\":{},\"decision_limit\":{},\"verify_every\":{},\"noninterference_every\":{},",
            "\"elapsed_s\":{:.6},\"games_s\":{:.3},\"dec_s\":{:.3},\"decisions\":{},\"chance_steps\":{},",
            "\"invariant_checks\":{},\"noninterference_checks\":{},\"p0_wins\":{},\"p1_wins\":{},\"draws\":{},\"sudden_death\":{},\"decision_capped\":{},",
            "\"trace_xor\":\"{:016x}\"}}"
        ),
        git_field,
        FormatConfig::STANDARD_2026_02.ruleset,
        corpus_name,
        pool_defs,
        decks.len(),
        specs.len(),
        covered_defs,
        exercised_defs,
        total.games,
        threads,
        opts.seed,
        opts.decision_limit,
        opts.verify_every,
        opts.noninterference_every,
        elapsed,
        total.games as f64 / elapsed.max(1e-9),
        total.decisions as f64 / elapsed.max(1e-9),
        total.decisions,
        total.chance_steps,
        total.invariant_checks,
        total.noninterference_checks,
        total.p0_wins,
        total.p1_wins,
        total.draws,
        total.sudden_death,
        total.decision_capped,
        total.trace_xor
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soak_standard_all_covers_every_pool_def_and_passes_invariants_and_noninterference() {
        let pool = prizeline_cards_standard::compile_standard_card_pool().unwrap();
        let opts = Options::parse(
            [
                "--corpus",
                "standard-all",
                "--games",
                "32",
                "--threads",
                "2",
                "--seed",
                "42",
                "--decision-limit",
                "128",
                "--verify-every",
                "8",
                "--noninterference-every",
                "4",
            ]
            .into_iter()
            .map(String::from),
        )
        .unwrap();
        let json = execute(&opts).unwrap();
        assert!(
            json.contains(&format!("\"corpus_covered_defs\":{}", pool.card_defs.len())),
            "every compiled standard def must be covered by corpus: {json}"
        );
        assert!(json.contains("\"games\":32"), "unexpected report: {json}");
    }

    #[test]
    fn soak_is_thread_count_invariant_and_probes_both_opening_seats() {
        let strip_timing = |report: &str| -> String {
            let mut out = String::with_capacity(report.len());
            for field in report.trim_matches(['{', '}']).split(',') {
                if field.starts_with("\"threads\":")
                    || field.starts_with("\"elapsed_s\":")
                    || field.starts_with("\"games_s\":")
                    || field.starts_with("\"dec_s\":")
                {
                    continue;
                }
                if !out.is_empty() {
                    out.push(',');
                }
                out.push_str(field);
            }
            out
        };
        let run_with_threads = |threads: &str| {
            let opts = Options::parse(
                [
                    "--corpus",
                    "worlds2026",
                    "--games",
                    "64",
                    "--threads",
                    threads,
                    "--seed",
                    "20261206",
                    "--decision-limit",
                    "128",
                    "--verify-every",
                    "16",
                    "--noninterference-every",
                    "8",
                ]
                .into_iter()
                .map(String::from),
            )
            .unwrap();
            strip_timing(&execute(&opts).unwrap())
        };
        assert_eq!(run_with_threads("1"), run_with_threads("4"));

        for every in [1u64, 2, 3, 4, 7, 1_000] {
            let mut p0_probed = 0u64;
            let mut p1_probed = 0u64;
            for ep in 0..(every * 8) {
                if should_check_noninterference(ep, every) {
                    if ep & 1 == 0 {
                        p0_probed += 1;
                    } else {
                        p1_probed += 1;
                    }
                }
            }
            assert_eq!(p0_probed, 4, "every={every} should probe P0 4 times");
            assert_eq!(p1_probed, 4, "every={every} should probe P1 4 times");
        }
        assert!(!should_check_noninterference(0, 0));
    }
}
