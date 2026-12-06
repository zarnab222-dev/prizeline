//! Legal-action generation while a VM prompt is pending.

use super::*;

impl MatchState {
    // --- VM Legal Action Generation ---

    pub(crate) fn collect_vm_prompt_legal_actions(
        &self,
        spec: &MatchSpec,
        chooser: Seat,
        prompt: PromptKind,
        list: &mut ActionList,
    ) {
        if prompt == PromptKind::VmConfirmTrigger {
            list.push(Action::ChooseCount { count: 0 });
            list.push(Action::ChooseCount { count: 1 });
            return;
        }

        let Some(frame) = self.top_frame() else {
            return;
        };
        if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec {
            return;
        }
        let ins = spec.program(ProgramId(frame.program_id)).instrs[frame.pc as usize];
        let actor = Seat::from_u8(frame.actor_seat);
        debug_assert_eq!(self.chooser(), chooser);

        match (prompt, ins) {
            (PromptKind::VmChooseCardDef, Instr::RevealTopToBench {seat,filter,..}) => {
                let owner=resolve_seat(actor,seat);
                let mut defs=[CardDefId(0); MAX_CARDS];
                let n=self.collect_distinct_pile_defs(spec,reveal_pile(owner),&mut defs);
                for &id in &defs[..n] {
                    let d=spec.def(id);
                    if d.is_basic_creature() && !d.enter_only_via_effect && d.matches_in(spec,filter,self.vm_source_species(spec)) {
                        list.push(Action::ChooseCardDef {def_id:id});
                    }
                }
                list.push(Action::Done);
            }
            (PromptKind::VmChooseCardDef, Instr::PickFromZone { src, filter, min, distinct_elements, dest: dest @ (PickDest::RevealInHand | PickDest::AttachAllToOneChosenSlot(_)), .. }) => {
                self.group_selection_actions(spec, src, filter, min, distinct_elements, dest, list);
            }
            (PromptKind::VmChooseSlot, Instr::PickFromZone {dest: PickDest::AttachAllToOneChosenSlot(filter), ..}) => {
                for slot in seat_slot_range(actor) {
                    if self.group_has_host(spec, slot, filter, None) { list.push(Action::ChooseSlot {slot: slot as u8}); }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::SlotOp { action, .. }) => {
                for card in self.attachments(usize::from(frame.flags[5])).filter(|&c| self.attachment_for_action(spec, c, action)) {
                    list.push(Action::ChooseCardDef { def_id: spec.def_id_of(card) });
                }
            }
            (PromptKind::VmChooseSlot, Instr::BounceSlots { seat, filter, .. }) => {
                for (idx, slot) in seat_slot_range(resolve_seat(actor, seat)).enumerate() {
                    if frame.target_picks(idx) == 0 && self.slot_matches_board_filter_from(spec, slot, filter, self.vm_source_species(spec)) {
                        list.push(Action::ChooseSlot { slot: slot as u8 });
                    }
                }
            }
            (
                PromptKind::VmChooseCount,
                Instr::ChooseMode {
                    count,
                    mode_conds,
                    ..
                },
            ) => {
                let host_slot = self.resolve_host_slot(frame);
                let source_card =
                    (frame.source_card != NONE_U8).then_some(CardId(frame.source_card));
                for mode in 0..count.min(3) {
                    let ok = mode_conds[mode as usize].is_none_or(|cond| {
                        self.eval_condition_excluding(
                            spec,
                            actor,
                            host_slot,
                            frame.flags[2],
                            (source_card, None),
                            cond,
                        )
                    });
                    if ok {
                        list.push(Action::ChooseCount { count: mode });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::SearchAttachToChosenBoard { board_filter, .. }) => {
                for s in seat_slot_range(actor) {
                    if frame.target_picks(s - active_slot(actor)) == 0
                        && self.slot_matches_board_filter_from(spec, s, board_filter, self.vm_source_species(spec)) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
                if frame.flags[4] > 0 {
                    list.push(Action::Done);
                }
            }
            (PromptKind::VmChooseCardDef, Instr::SearchAttachToChosenBoard { energy, .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, deck_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    if spec.def(def_id).matches_filter(CardFilter::BasicEnergyOfElement(energy)) {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                list.push(Action::Done);
            }
            (PromptKind::VmChooseCardDef, Instr::SwapHostWithDeckCard { filter }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, deck_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    let def = spec.def(def_id);
                    if def.supertype == Supertype::Creature && def.matches_in(spec, filter, self.vm_source_species(spec)) {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                list.push(Action::Done);
            }
            (PromptKind::VmChooseCardDef, Instr::GuessHiddenStat) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, hand_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    if spec.def(def_id).supertype == Supertype::Creature {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                if list.is_empty() {list.push(Action::Done);}
            }
            (PromptKind::VmChooseCount, Instr::GuessHiddenStat) => {
                // Zero cannot be printed HP on an admitted creature. It represents
                // all guesses outside the public catalog, including a deliberate miss.
                list.push(Action::GuessHp { hp: 0 });
                for def in &spec.card_defs {
                    if def.supertype == Supertype::Creature {
                        list.push(Action::GuessHp { hp: def.hp });
                    }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::SearchDeckTripleToHand { filters }) => {
                self.group_selection_actions(spec,PickZone::Deck,filters[usize::from(frame.flags[5])],0,false,PickDest::ActorHand,list);
            }
            (PromptKind::VmChooseCardDef, Instr::SearchDeckPairToHand { first, second }) => {
                let filter = if frame.stage == 1 { first } else { second };
                let skip = if frame.stage == 2 { frame.flags[1] } else { NONE_U8 };
                let mut defs = [CardDefId(0); MAX_CARDS];
                let mut n = 0usize;
                let mut cur = self.piles[deck_pile(actor)].head;
                while cur != NONE_U8 {
                    if cur != skip {
                        let def_id = spec.def_id_of(CardId(cur));
                        if !defs[..n].contains(&def_id) {
                            defs[n] = def_id;
                            n += 1;
                        }
                    }
                    cur = self.cards[cur as usize].next;
                }
                defs[..n].sort_unstable();
                for &def_id in &defs[..n] {
                    if spec.def(def_id).matches_in(spec, filter, self.vm_source_species(spec)) {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                list.push(Action::Done);
            }
            (PromptKind::VmChooseCardDef, Instr::SearchEvolution { .. } | Instr::SearchAndEvolveFromDeck | Instr::SearchAndEvolveHostFromDeck) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, deck_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    let def = spec.def(def_id);
                    if let Instr::SearchEvolution {card, ..} = ins && !def.matches_in(spec, card, self.vm_source_species(spec)) { continue; }
                    let legal = if ins == Instr::SearchAndEvolveHostFromDeck {
                        self.resolve_host_slot(frame).is_some_and(|host| {
                            !def.enter_only_via_effect && matches!(def.stage, Some(Stage::Stage1 | Stage::Stage2))
                                && def.evolves_from_species == Some(spec.def_of(CardId(self.board[host].root_card)).species_id)
                        })
                    } else if frame.stage == 1 {
                        seat_slot_range(actor).any(|s| self.deck_evolution_matches(spec, ins, s, def))
                    } else {
                        self.evolves_onto(spec, frame.flags[1] as usize, def, Stage::Stage2)
                    };
                    if legal {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                list.push(Action::Done);
            }
            (PromptKind::VmChooseSlot, Instr::SearchEvolution { .. } | Instr::SearchAndEvolveFromDeck) => {
                let def = spec.def_of(CardId(self.piles[reveal_pile(actor)].head));
                for s in seat_slot_range(actor) {
                    if self.deck_evolution_matches(spec, ins, s, def) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardHandDownTo { .. } | Instr::DiscardHandExactly { .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, hand_pile(chooser), &mut defs);
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
            }
            (PromptKind::VmChooseSlot, Instr::MoveHostEnergyUnitsToChosenBench { .. }) => {
                let host = self.resolve_host_slot(frame).expect("energy host");
                for s in self.own_matching_bench(spec, actor, BoardFilter::Any) {
                    if s != host {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardHostEnergyByUnits { .. } | Instr::MoveHostEnergyUnitsToChosenBench { .. }) => {
                let elem = match ins {
                    Instr::DiscardHostEnergyByUnits { element, .. } => element,
                    _ => None,
                };
                if frame.flags[6] == 0 {
                    list.push(Action::Done);
                }
                let host = self.resolve_host_slot(frame).expect("energy host");
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.distinct_attached_energy_defs(spec, host, &mut defs);
                for &def_id in &defs[..n] {
                    if self.find_attached_energy_by_def(spec, host, def_id)
                        .is_some_and(|card| {
                            let (lane, units) = self.energy_units(spec, host, card);
                            units > 0
                                && elem.is_none_or(|e| {
                                    (crate::spec::energy_lane_mask(lane) & (1u16 << e as u8)) != 0
                                })
                        })
                    {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::DevolveOwnSlot { element }) => {
                for s in seat_slot_range(actor).filter(|&s| self.can_devolve(spec, s, element)) {
                    list.push(Action::ChooseSlot { slot: s as u8 });
                }
            }
            (PromptKind::VmChooseCount, Instr::DevolveOwnSlot { .. }) => {
                let depth = self.evo_depth(frame.flags[4] as usize);
                for count in 1..=depth {
                    list.push(Action::ChooseCount { count });
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::MoveAttachedEnergy { .. }
                | Instr::MoveEnergyBetween { .. } | Instr::MoveAttachedEnergyFiltered { .. }
                | Instr::MoveOppEnergyBetweenOppSlots
                | Instr::MoveOppActiveEnergyToBench
                | Instr::MoveHostEnergyToBench { .. },
            ) => {
                let seat = if matches!(ins, Instr::MoveOppActiveEnergyToBench | Instr::MoveOppEnergyBetweenOppSlots) {
                    actor.opponent()
                } else {
                    actor
                };
                if frame.stage == 1 && matches!(ins, Instr::MoveEnergyBetween {..}) && frame.flags[6] > 0 {
                    list.push(Action::Done);
                }
                for s in seat_slot_range(seat) {
                    let eligible = if frame.stage == 1 {
                        self.energy_move_source(spec, ins, s)
                            && seat_slot_range(seat).any(|d| self.energy_move_dest(spec, ins, s, d))
                    } else {
                        self.energy_move_dest(spec, ins, frame.flags[4] as usize, s)
                    };
                    if eligible {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::MoveAttachedEnergy { .. }
                | Instr::MoveEnergyBetween { .. } | Instr::MoveAttachedEnergyFiltered { .. }
                | Instr::MoveOppEnergyBetweenOppSlots
                | Instr::MoveOppActiveEnergyToBench
                | Instr::MoveHostEnergyToBench { .. },
            ) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let src = frame.flags[4] as usize;
                let n = self.distinct_attached_energy_defs(spec, src, &mut defs);
                for &def_id in &defs[..n] {
                    if self.find_attached_energy_by_def(spec, src, def_id)
                        .is_some_and(|c| self.energy_can_move(spec, ins, src, c)) {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::TopDeckPick {
                    filter, min, dest, ..
                },
            ) => {
                let dest_ok = match dest {
                    PickDest::AttachToHost => self.resolve_host_slot(frame).is_some(),
                    PickDest::AttachToChosenActorSlots => {
                        seat_slot_range(actor).any(|s| self.board[s].is_occupied())
                    }
                    _ => true,
                };
                if dest_ok {
                    let mut defs = [CardDefId(0); MAX_CARDS];
                    let n = self.collect_distinct_pile_defs(spec, reveal_pile(actor), &mut defs);
                    for &def_id in &defs[..n] {
                        if spec
                            .def(def_id)
                            .matches_in(spec, filter, self.vm_source_species(spec))
                            && self.pick_card_has_destination(spec, dest, spec.def(def_id))
                        {
                            list.push(Action::ChooseCardDef { def_id });
                        }
                    }
                }
                if frame.flags[4] >= min || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            (PromptKind::VmChooseCardDef, Instr::BottomDeckPick { filter, min, .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, reveal_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    if spec
                        .def(def_id)
                        .matches_in(spec, filter, self.vm_source_species(spec))
                    {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                if frame.flags[4] >= min || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::TopDeckPick {
                    dest: PickDest::AttachToChosenActorSlots,
                    ..
                },
            ) => {
                let held = self.piles[shuffle_buf_pile(actor)].head;
                for s in seat_slot_range(actor) {
                    if held != NONE_U8 && self.energy_accepts_host(spec, s, spec.def_of(CardId(held))) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::DiscardTools { min, .. } | Instr::DiscardOwnBoardEnergyFiltered { min, .. },
            ) => {
                if frame.stage == 1 {
                    for s in 0..self.board.len() {
                        if self.vm_loop_slot_eligible(spec, ins, actor, s) {
                            list.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                    if frame.flags[4] >= min || list.is_empty() {
                        list.push(Action::Done);
                    }
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::DiscardOwnBoardEnergy { .. } | Instr::MoveOppDamageCounters { .. },
            ) => {
                if frame.stage == 1 {
                    for s in 0..self.board.len() {
                        if self.vm_loop_slot_eligible(spec, ins, actor, s) {
                            list.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                    list.push(Action::Done);
                } else {
                    let src = frame.flags[5] as usize;
                    for d in seat_slot_range(actor.opponent()) {
                        if self.opp_counter_dst_ok(actor, src, d) {
                            list.push(Action::ChooseSlot { slot: d as u8 });
                        }
                    }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardTools { .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.attached_tool_defs(spec, frame.flags[5] as usize, &mut defs);
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardOwnBoardEnergy { .. } | Instr::DiscardOwnBoardEnergyFiltered { .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.distinct_host_matching_energy_defs(spec, frame.flags[5] as usize, board_energy_filter(ins), &mut defs);
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
            }
            (PromptKind::VmChooseSlot, Instr::SwitchOwnMatchingBenchToActive { filter, .. }) => {
                for s in self.own_matching_bench(spec, actor, filter) {
                    list.push(Action::ChooseSlot { slot: s as u8 });
                }
            }
            (PromptKind::VmChooseSlot, Instr::HealSlotAndDiscardAttachedEnergy { seat, filter, .. }) => {
                let source_species = self.vm_source_species(spec);
                for s in seat_slot_range(resolve_seat(actor, seat)) {
                    if self.slot_matches_board_filter_from(spec, s, filter, source_species)
                        && !self.vm_effect_blocked(spec, s)
                    {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::ChooseBoardSlot { seat, filter }) => {
                let target_seat = resolve_seat(actor, seat);
                let source_species = self.vm_source_species(spec);
                for s in seat_slot_range(target_seat) {
                    if self.slot_matches_board_filter_from(spec, s, filter, source_species) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::BenchSnipeDamage { .. } | Instr::PlaceCountersOnChosenOppSlot { .. },
            ) => {
                let opp = actor.opponent();
                for s in seat_slot_range(opp) {
                    if self.board[s].is_occupied() {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::DistributeBenchCounters { .. }) => {
                let opp = actor.opponent();
                let limit = self.header.bench_limit[opp as usize] as usize;
                for b in 0..limit {
                    let s = bench_slot(opp, b);
                    if self.board[s].is_occupied() {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::MoveDamageCounters { .. }) => {
                if frame.stage == 1 {
                    for s in seat_slot_range(actor) {
                        if self.board[s].is_occupied() && self.board[s].damage >= 10 {
                            list.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                } else if frame.stage == 2 {
                    let opp = actor.opponent();
                    for s in seat_slot_range(opp) {
                        if self.board[s].is_occupied() {
                            list.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                }
            }
            (PromptKind::VmChooseCount, Instr::MoveDamageCounters { max_counters }) => {
                let src = frame.flags[4] as usize;
                let src_counters = (self.board[src].damage / 10).min(u8::MAX as u16) as u8;
                let max_move = max_counters.min(src_counters);
                for count in 1..=max_move {
                    list.push(Action::ChooseCount { count });
                }
            }
            (PromptKind::VmChooseSlot, Instr::SwitchActive { seat }) => {
                let target_seat = resolve_seat(actor, seat);
                let limit = self.header.bench_limit[target_seat as usize] as usize;
                for b in 0..limit {
                    let s = bench_slot(target_seat, b);
                    if self.board[s].is_occupied() {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::EvolutionSkipBasicToStage2) => {
                for s in seat_slot_range(actor) {
                    if self.slot_has_evolution_skip_target(spec, actor, s) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::EvolutionSkipBasicToStage2) => {
                let basic_slot = frame.flags[4] as usize;
                let basic_def = spec.def_of(CardId(self.board[basic_slot].root_card));
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, hand_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    if stage2_can_skip_onto_basic(spec, basic_def, spec.def(def_id)) {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::DiscardOppEnergy { special_only }) => {
                let opp = actor.opponent();
                for s in seat_slot_range(opp) {
                    if self.board[s].is_occupied()
                        && !self.vm_effect_blocked(spec, s)
                        && self.slot_has_attached_energy(spec, s, special_only)
                    {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardOppEnergy { special_only }) => {
                let target_slot = frame.flags[4] as usize;
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.distinct_attached_energy_defs_filtered(
                    spec,
                    target_slot,
                    special_only,
                    &mut defs,
                );
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
            }
            (PromptKind::VmChooseCardDef, Instr::TopDeckSplit { .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, reveal_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::PickFromZone {
                    zone_owner,
                    src,
                    filter,
                    distinct_elements,
                    dest,
                    ..
                },
            ) => {
                let src_seat = resolve_seat(actor, zone_owner);
                let src_pile = pick_zone_pile(src_seat, src);
                let picked = frame.flags[4];
                let eff_min = frame.flags[5];
                let used_mask = frame.regs[0];
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, src_pile, &mut defs);
                if picked == frame.flags[6] {
                    list.push(Action::Done);
                    return;
                }
                for &def_id in &defs[..n] {
                    let def = spec.def(def_id);
                    if def.matches_in(spec, filter, self.vm_source_species(spec))
                        && self.pick_card_has_destination(spec, dest, def)
                        && (dest != PickDest::ActorBench
                            || filter != CardFilter::SameSpeciesAsSource
                            || def.is_basic_creature())
                        && (!distinct_elements || (used_mask & (1u16 << (def.element as u8))) == 0)
                    {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                if picked >= eff_min || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::PickFromZone {
                    dest:
                        dest @ (PickDest::SplitHandAndAttach
                        | PickDest::AttachToChosenActorSlots
                        | PickDest::AttachToMatchingActorSlots(_)),
                    ..
                },
            ) => {
                let source_species = self.vm_source_species(spec);
                for s in seat_slot_range(actor) {
                    let filter = if let PickDest::AttachToMatchingActorSlots(filter) = dest {
                        filter
                    } else {
                        BoardFilter::Any
                    };
                    let held = self.piles[reveal_pile(actor)].head;
                    if held != NONE_U8 && self.energy_accepts_host(spec, s, spec.def_of(CardId(held)))
                        && self.slot_matches_board_filter_from(spec, s, filter, source_species) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::CopyBenchAttack { filter }) => {
                let source_species = self.vm_source_species(spec);
                let host_slot = self.resolve_host_slot(frame);
                let attack_idx = (frame.flags[7] & 0x7F).checked_sub(1);
                for s in seat_slot_range(actor) {
                    if !is_active_slot(s)
                        && self.slot_matches_board_filter_from(spec, s, filter, source_species)
                        && self.copyable_attack_mask(spec, actor, host_slot, s, attack_idx) != 0
                    {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseCount, Instr::CopyLastDiscardedAttack {..}) => {
                for count in 0..2 { if frame.flags[5] & (1 << count) != 0 { list.push(Action::ChooseCount {count}); } }
            }
            (PromptKind::VmChooseCount, Instr::CopyBenchAttack { .. } | Instr::CopyOppAttack {..} | Instr::CopyOppActiveAttackIfTera) => {
                let host_slot = self.resolve_host_slot(frame);
                let attack_idx = (frame.flags[7] & 0x7F).checked_sub(1);
                let mask = self.copyable_attack_mask(
                    spec,
                    actor,
                    host_slot,
                    frame.flags[4] as usize,
                    attack_idx,
                );
                for idx in 0..2u8 {
                    if mask & (1 << idx) != 0 {
                        list.push(Action::ChooseCount { count: idx });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::MoveOwnEnergyToHost { .. }) => {
                let host = self.resolve_host_slot(frame);
                for s in seat_slot_range(actor) {
                    if host.is_some_and(|dst| self.can_supply_host(spec, s, dst)) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
                list.push(Action::Done);
            }
            (PromptKind::VmChooseCardDef, Instr::MoveOwnEnergyToHost { .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let src = frame.flags[4] as usize;
                let n = self.distinct_attached_energy_defs(spec, src, &mut defs);
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::MoveHostEnergy { min, filter, .. },
            ) => {
                if let Some(host) = self.resolve_host_slot(frame) {
                    let mut defs = [CardDefId(0); MAX_CARDS];
                    let n = self.distinct_host_matching_energy_defs(spec, host, filter, &mut defs);
                    for &def_id in &defs[..n] {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                if frame.flags[4] >= min || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::AttachToDistinctTargets {
                    board_filter,
                    min_targets,
                    ..
                },
            ) => {
                let source_species = self.vm_source_species(spec);
                let base = active_slot(actor);
                for s in seat_slot_range(actor) {
                    let bit = 1u16 << (s - base);
                    if (frame.regs[0] & bit) == 0
                        && self.slot_matches_board_filter_from(
                            spec,
                            s,
                            board_filter,
                            source_species,
                        )
                    {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
                if frame.regs[0].count_ones() >= u32::from(min_targets) || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::AttachToDistinctTargets {
                    src, card_filter, ..
                },
            ) => {
                let pile = pick_zone_pile(actor, src);
                let source_species = self.vm_source_species(spec);
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, pile, &mut defs);
                for &def_id in &defs[..n] {
                    if spec.def(def_id).matches_in(spec, card_filter, source_species)
                        && self.energy_accepts_host(spec, frame.flags[5] as usize, spec.def(def_id)) {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                if src == PickZone::Deck || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            (PromptKind::VmChooseCount, Instr::LockChosenOppAttackSlot) => {
                let target = active_slot(actor.opponent());
                let attacks = spec.def_of(CardId(self.board[target].root_card)).attacks;
                for (idx, atk) in attacks.into_iter().enumerate() {
                    if atk.is_some() {
                        list.push(Action::ChooseCount { count: idx as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::BenchSnipeFiltered { .. } | Instr::AllocateOppDamage { .. } | Instr::TargetedHits(_)) => {
                let owner = if let Instr::TargetedHits(h) = ins { resolve_seat(actor,h.seat) } else { actor.opponent() };
                for (idx, slot) in seat_slot_range(owner).enumerate() {
                    let eligible = match ins {
                        Instr::TargetedHits(h) => (!h.distinct || frame.target_picks(idx) == 0) && self.slot_matches_board_filter_from(spec,slot,h.filter,self.vm_source_species(spec)),
                        Instr::BenchSnipeFiltered { filter, .. } => frame.target_picks(idx) == 0
                            && self.slot_matches_board_filter_from(spec, slot, filter, self.vm_source_species(spec)),
                        _ => self.board[slot].is_occupied(),
                    };
                    if eligible {
                        list.push(Action::ChooseSlot { slot: slot as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::SwitchActiveFiltered { seat, filter, .. }) => {
                for slot in seat_slot_range(resolve_seat(actor, seat)).skip(1) {
                    if self.slot_matches_board_filter_from(spec, slot, filter, self.vm_source_species(spec)) {
                        list.push(Action::ChooseSlot { slot: slot as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::MultiplyOppCounters { min_targets, .. }) => {
                let opp = actor.opponent();
                let base = active_slot(opp);
                for s in seat_slot_range(opp) {
                    let bit = 1u16 << (s - base);
                    if (frame.regs[0] & bit) == 0 && self.board[s].is_occupied() {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
                if frame.flags[4] >= min_targets || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            _ => {}
        }
    }
}
