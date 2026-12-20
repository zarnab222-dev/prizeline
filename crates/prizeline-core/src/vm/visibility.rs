//! Visibility and noninterference queries over in-flight VM prompts (used by `view` and `state`).

use super::*;

impl MatchState {
    // --- Visibility / noninterference helpers queried by the `view` and `state` modules ---

    /// Returns `Some(deck_owner)` when `viewer` is currently viewing `deck_owner`'s deck
    /// inside either a legacy deck search prompt or a VM `PickFromZone { src: Deck }` prompt.
    pub(crate) fn active_deck_search_owner(&self, spec: &MatchSpec, viewer: Seat) -> Option<Seat> {
        if self.phase() != Phase::AwaitPrompt || self.chooser() != viewer {
            return None;
        }
        match PromptKind::from_u8(self.header.prompt_kind) {
            PromptKind::ChooseDeckSearchCard => Some(viewer),
            PromptKind::VmChooseCardDef => {
                let frame = self.top_frame()?;
                if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec {
                    return None;
                }
                let ins = *spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize)?;
                match (frame.stage, ins) {
                    (1, Instr::SwapHostWithDeckCard { .. }) => Some(viewer),
                    (2, Instr::SearchAttachToChosenBoard { .. }) => Some(viewer),
                    (1, Instr::SearchAndEvolveHostFromDeck) | (1 | 3, Instr::SearchAndEvolveFromDeck | Instr::SearchEvolution { .. }) | (1 | 2, Instr::SearchDeckPairToHand { .. }) | (1..=3, Instr::SearchDeckTripleToHand { .. }) => Some(viewer),
                    (
                        1,
                        Instr::PickFromZone {
                            zone_owner,
                            src: PickZone::Deck,
                            ..
                        },
                    ) => Some(resolve_seat(Seat::from_u8(frame.actor_seat), zone_owner)),
                    (
                        2,
                        Instr::AttachToDistinctTargets {
                            src: PickZone::Deck,
                            ..
                        },
                    ) => Some(Seat::from_u8(frame.actor_seat)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Returns true when `viewer` just picked a card from their own deck under `SplitHandAndAttach`
    /// and is now choosing a board slot to attach it to (deck still unshuffled, separate from prizes).
    pub(crate) fn is_vm_deck_split_attach_slot(&self, spec: &MatchSpec, viewer: Seat) -> bool {
        if self.phase() != Phase::AwaitPrompt
            || self.chooser() != viewer
            || PromptKind::from_u8(self.header.prompt_kind) != PromptKind::VmChooseSlot
        {
            return false;
        }
        let Some(frame) = self.top_frame() else {
            return false;
        };
        if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec || frame.stage != 2 {
            return false;
        }
        let Some(&ins) = spec
            .program(ProgramId(frame.program_id))
            .instrs
            .get(frame.pc as usize)
        else {
            return false;
        };
        matches!(
            ins,
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                dest: PickDest::SplitHandAndAttach | PickDest::AttachToChosenActorSlots | PickDest::AttachToMatchingActorSlots(_),
                ..
            }
        )
    }

    /// Actor of a pending `PickFromZone { dest: ActorTopDeckOrdered }` whose held cards (in
    /// the actor's reveal pile, in pick order = final top order) still await placement.
    /// When `actor` is mid-prompt on a `TopDeckPick`/`BottomDeckPick` with `picked > 0`,
    /// return its `(filter, source_species)` so filtered split resampling only places
    /// eligible cards in the already-picked `Zone::Hand` slots.
    pub(crate) fn active_top_deck_pick_filter(
        &self,
        spec: &MatchSpec,
        actor: Seat,
    ) -> Option<(CardFilter, Option<u16>, usize)> {
        if self.phase() != Phase::AwaitPrompt
            || self.chooser() != actor
            || PromptKind::from_u8(self.header.prompt_kind) != PromptKind::VmChooseCardDef
        {
            return None;
        }
        let frame = self.top_frame()?;
        if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec || frame.flags[4] == 0 {
            return None;
        }
        let picked = frame.flags[4] as usize;
        match *spec
            .program(ProgramId(frame.program_id))
            .instrs
            .get(frame.pc as usize)?
        {
            Instr::TopDeckPick {
                filter,
                reveal_public: false,
                dest: PickDest::ActorHand,
                ..
            }
            | Instr::BottomDeckPick {
                filter,
                reveal_public: false,
                ..
            } => Some((filter, self.vm_source_species(spec), picked)),
            _ => None,
        }
    }

    pub(crate) fn pending_ordered_top_actor(&self, spec: &MatchSpec) -> Option<Seat> {
        let frame = self.top_frame()?;
        if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec
            || !matches!(self.phase(), Phase::AwaitPrompt | Phase::AwaitChance)
        {
            return None;
        }
        matches!(
            spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize),
            Some(Instr::PickFromZone { dest: PickDest::ActorTopDeckOrdered, .. })
        )
        .then(|| Seat::from_u8(frame.actor_seat))
    }

    pub(crate) fn pending_guess_card(&self, spec: &MatchSpec) -> Option<CardId> {
        let frame = self.top_frame()?;
        (self.phase() == Phase::AwaitPrompt
            && self.header.prompt_kind == PromptKind::VmChooseCount as u8
            && frame.resume_tag == ResumeTag::VmExec as u8
            && frame.stage == 2
            && matches!(
                spec.program(ProgramId(frame.program_id))
                    .instrs
                    .get(frame.pc as usize),
                Some(Instr::GuessHiddenStat)
            ))
        .then_some(CardId(frame.flags[4]))
    }

    pub fn announced_species(&self, spec: &MatchSpec) -> Option<u16> {
        self.pending_guess_card(spec)
            .map(|card| spec.def_of(card).species_id)
    }

    /// A privately selected attachment must remain eligible after hidden resampling.
    pub(crate) fn hidden_attachment_constraint(
        &self,
        spec: &MatchSpec,
        viewer: Seat,
    ) -> Option<(CardId, CardFilter, Option<Element>)> {
        let frame = self.top_frame()?;
        if self.phase() != Phase::AwaitPrompt
            || self.chooser() == viewer
            || frame.resume_tag != ResumeTag::VmExec as u8
        {
            return None;
        }
        if frame.stage != 2 {
            return None;
        }
        let Instr::PickFromZone {
            dest: PickDest::SplitHandAndAttach | PickDest::AttachToChosenActorSlots | PickDest::AttachToMatchingActorSlots(_),
            filter,
            distinct_elements,
            ..
        } = spec.program(ProgramId(frame.program_id)).instrs[frame.pc as usize]
        else {
            return None;
        };
        let held = CardId(self.piles[reveal_pile(self.chooser())].head);
        let _ = distinct_elements;
        Some((held, filter, None))
    }

    /// Public slot choices already announced in this instruction, with absent slots set to NONE_U8.
    pub(crate) fn vm_prompt_context(&self, spec: &MatchSpec) -> Option<[u8; 3]> {
        let frame = self.top_frame()?;
        if self.phase() != Phase::AwaitPrompt
            || frame.resume_tag != ResumeTag::VmExec as u8
            || !matches!(
                PromptKind::from_u8(self.header.prompt_kind),
                PromptKind::VmChooseSlot | PromptKind::VmChooseCount | PromptKind::VmChooseCardDef
            )
        {
            return None;
        }
        match spec.program(ProgramId(frame.program_id)).instrs[frame.pc as usize] {
            Instr::MoveDamageCounters { .. } => Some([
                frame.stage,
                if frame.stage >= 2 {
                    frame.flags[4]
                } else {
                    NONE_U8
                },
                if frame.stage >= 3 {
                    frame.flags[5]
                } else {
                    NONE_U8
                },
            ]),
            Instr::PickFromZone {
                dest:
                    PickDest::SplitHandAndAttach
                    | PickDest::AttachToChosenActorSlots
                    | PickDest::AttachToMatchingActorSlots(_)
                    | PickDest::AttachToSelectedSlot,
                ..
            } if frame.stage == 2 || frame.flags[1] != NONE_U8 => {
                Some([frame.stage, NONE_U8, frame.flags[1]])
            }
            Instr::SearchAttachToChosenBoard { .. } if frame.stage == 2 =>
                Some([frame.stage, NONE_U8, frame.flags[1]]),
            Instr::EvolutionSkipBasicToStage2 => Some([
                frame.stage,
                NONE_U8,
                if frame.stage >= 2 {
                    frame.flags[4]
                } else {
                    NONE_U8
                },
            ]),
            Instr::DiscardTools { .. }
            | Instr::DiscardOwnBoardEnergy { .. }
            | Instr::DiscardOwnBoardEnergyFiltered { .. }
            | Instr::MoveOppDamageCounters { .. } => Some([
                frame.stage,
                if frame.stage >= 2 {
                    frame.flags[5]
                } else {
                    NONE_U8
                },
                NONE_U8,
            ]),
            Instr::SearchDeckPairToHand { .. } | Instr::SearchDeckTripleToHand { .. } => Some([frame.stage, NONE_U8, NONE_U8]),
            ins @ (Instr::DiscardHostEnergyByUnits { .. }
                | Instr::HitWithEnergyDiscard { .. }
                | Instr::MoveHostEnergyUnitsToChosenBench { .. }) => {
                let src = self.resolve_host_slot(frame).map_or(NONE_U8, |s| s as u8);
                let dst = match (frame.stage, ins) {
                    (2, Instr::MoveHostEnergyUnitsToChosenBench { .. }) => frame.flags[5],
                    (2, Instr::HitWithEnergyDiscard { .. }) => frame.regs[0] as u8,
                    _ => NONE_U8,
                };
                Some([frame.stage, src, dst])
            }
            Instr::MoveAttachedEnergy { .. }
            | Instr::MoveEnergyBetween { .. } | Instr::MoveAttachedEnergyFiltered { .. }
            | Instr::MoveOppEnergyBetweenOppSlots
            | Instr::MoveOppActiveEnergyToBench
            | Instr::DiscardOppEnergy { .. } => Some([
                frame.stage,
                if frame.stage >= 2 {
                    frame.flags[4]
                } else {
                    NONE_U8
                },
                NONE_U8,
            ]),
            _ => None,
        }
    }

    /// Energy units still required by a pending host-energy payment or transfer.
    pub fn prompt_remaining_energy_units(&self, spec: &MatchSpec) -> Option<u8> {
        let frame = self.top_frame()?;
        if self.phase() != Phase::AwaitPrompt || frame.resume_tag != ResumeTag::VmExec as u8 {
            return None;
        }
        match spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize)? {
            Instr::HitWithEnergyDiscard { .. } if frame.stage == 2 => Some(frame.flags[6]),
            Instr::DiscardHostEnergyByUnits { .. } | Instr::MoveHostEnergyUnitsToChosenBench { .. } => Some(frame.flags[6]),
            _ => None,
        }
    }

    /// Maximum additional cards selectable when paying the remaining energy units.
    pub fn prompt_remaining_energy_cards(&self, spec: &MatchSpec) -> Option<u8> {
        self.prompt_remaining_energy_units(spec)?;
        Some(self.top_frame()?.flags[4])
    }

    /// Selection order of allied attachment recipients, indexed from the acting Active.
    pub fn pending_attachment_hosts(&self, spec: &MatchSpec) -> Option<[u8; 9]> {
        let frame = self.top_frame()?;
        if !matches!(self.phase(), Phase::AwaitPrompt | Phase::AwaitChance)
            || frame.resume_tag != ResumeTag::VmExec as u8
            || !matches!(spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize),
                Some(Instr::SearchAttachToChosenBoard { .. }))
        {
            return None;
        }
        Some(std::array::from_fn(|k| frame.target_picks(k)))
    }

    pub fn pending_hit(&self, spec: &MatchSpec) -> Option<(ChanceKind, u8, u8)> {
        if self.phase() != Phase::AwaitChance {
            return None;
        }
        let f = self.top_frame()?;
        let kind = ChanceKind::from_u8(self.header.chance_kind);
        match kind {
            ChanceKind::DamagePreventCoin | ChanceKind::KoSurviveCoin => {
                Some((kind, f.flags[0], f.flags[1]))
            }
            ChanceKind::TargetHitCoin => {
                let Instr::TargetedHits(h) =
                    spec.program(ProgramId(f.program_id)).instrs[f.pc as usize]
                else {
                    return None;
                };
                let actor = Seat::from_u8(f.actor_seat);
                Some((
                    kind,
                    self.resolve_host_slot(f).unwrap_or(active_slot(actor)) as u8,
                    active_slot(resolve_seat(actor, h.seat)) as u8 + f.flags[6],
                ))
            }
            _ => None,
        }
    }

    pub fn allocation_owner(&self, spec: &MatchSpec) -> Option<Seat> {
        let frame = self.top_frame()?;
        if self.phase() != Phase::AwaitPrompt
            || self.prompt_kind() != PromptKind::VmChooseSlot
            || frame.resume_tag != ResumeTag::VmExec as u8
        {
            return None;
        }
        let rel = match spec.program(ProgramId(frame.program_id)).instrs[frame.pc as usize] {
            Instr::TargetedHits(h) => h.seat,
            Instr::BounceSlots { seat, .. } => seat,
            Instr::AllocateOppDamage { .. } | Instr::BenchSnipeFiltered { .. } => RelSeat::Opponent,
            _ => return None,
        };
        Some(resolve_seat(Seat::from_u8(frame.actor_seat), rel))
    }

    /// Public hit allocations to the opposing Active (index 0) and Bench (1..9),
    /// plus the number of required selections still available.
    pub fn pending_damage_allocation(&self, spec: &MatchSpec) -> Option<([u8; 9], u8)> {
        let frame = self.top_frame()?;
        if self.phase() != Phase::AwaitPrompt || self.prompt_kind() != PromptKind::VmChooseSlot
            || frame.resume_tag != ResumeTag::VmExec as u8
        {
            return None;
        }
        let picks = match spec.program(ProgramId(frame.program_id)).instrs[frame.pc as usize] {
            Instr::BenchSnipeFiltered { max_targets, filter, .. } => {
                let opp = Seat::from_u8(frame.actor_seat).opponent();
                let eligible = seat_slot_range(opp).filter(|&s| {
                    self.slot_matches_board_filter_from(spec, s, filter, self.vm_source_species(spec))
                }).count() as u8;
                max_targets.min(eligible)
            }
            Instr::BounceSlots{seat,count,filter,..} => count.min(seat_slot_range(resolve_seat(Seat::from_u8(frame.actor_seat),seat)).filter(|&s|self.slot_matches_board_filter_from(spec,s,filter,self.vm_source_species(spec))).count() as u8),
            Instr::TargetedHits(h) if h.distinct => h.picks.min(seat_slot_range(resolve_seat(Seat::from_u8(frame.actor_seat), h.seat)).filter(|&s| self.slot_matches_board_filter_from(spec, s, h.filter, self.vm_source_species(spec))).count() as u8),
            Instr::TargetedHits(h) => h.picks,
            Instr::AllocateOppDamage { picks, .. } => picks,
            _ => return None,
        };
        Some((std::array::from_fn(|k| frame.target_picks(k)), picks.saturating_sub(frame.flags[4])))
    }

    /// Damage counters still to be placed by the pending allocation prompt
    /// (attack bench counters or VM `DistributeBenchCounters`), `None` otherwise.
    pub fn prompt_remaining_damage_counters(&self, spec: &MatchSpec) -> Option<u8> {
        if self.phase() != Phase::AwaitPrompt {
            return None;
        }
        let frame = self.top_frame()?;
        match (PromptKind::from_u8(self.header.prompt_kind), ResumeTag::from_u8(frame.resume_tag)) {
            (PromptKind::ChooseBenchCounterTarget, _) => Some(frame.flags[0]),
            (PromptKind::VmChooseSlot, ResumeTag::VmExec) => {
                match spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize) {
                    Some(Instr::DistributeBenchCounters { .. }) => Some(frame.flags[4]),
                    Some(Instr::MoveOppDamageCounters { max_counters }) => {
                        Some(max_counters.saturating_sub(frame.flags[4]))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Board slot whose attached card the pending prompt removes or moves, as
    /// already selected publicly by the chooser (`None` when not applicable).
    pub fn prompt_selected_host_slot(&self, spec: &MatchSpec) -> Option<u8> {
        if self.phase() != Phase::AwaitPrompt {
            return None;
        }
        match PromptKind::from_u8(self.header.prompt_kind) {
            PromptKind::ChooseOpponentEnergyCard => {
                let frame = self.top_frame()?;
                (ResumeTag::from_u8(frame.resume_tag) == ResumeTag::TrainerHammerDiscardCard)
                    .then_some(frame.flags[0])
            }
            PromptKind::ChooseRetreatEnergy => Some(active_slot(self.chooser()) as u8),
            PromptKind::VmChooseCardDef => self
                .vm_prompt_context(spec)
                .map(|[_, src, _]| src)
                .filter(|&src| src != NONE_U8),
            _ => None,
        }
    }

    /// True when the pending prompt is choosing which card to keep from a
    /// top-of-deck split (`SimpleEffect::TopDeckSplit` or `Instr::TopDeckSplit`).
    pub fn is_top_deck_split_prompt(&self, spec: &MatchSpec) -> bool {
        if self.phase() != Phase::AwaitPrompt {
            return false;
        }
        match PromptKind::from_u8(self.header.prompt_kind) {
            PromptKind::ChooseTopDeckKeep => true,
            PromptKind::VmChooseCardDef => {
                let Some(frame) = self.top_frame() else {
                    return false;
                };
                ResumeTag::from_u8(frame.resume_tag) == ResumeTag::VmExec
                    && matches!(
                        spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize),
                        Some(Instr::TopDeckSplit { .. })
                    )
            }
            _ => false,
        }
    }

    /// Source `(owner_seat, zone)` of an active `Instr::PickFromZone` prompt.
    pub fn prompt_pick_source(&self, spec: &MatchSpec) -> Option<(Seat, PickZone)> {
        if self.phase() != Phase::AwaitPrompt
            || PromptKind::from_u8(self.header.prompt_kind) != PromptKind::VmChooseCardDef
        {
            return None;
        }
        let frame = self.top_frame()?;
        if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec {
            return None;
        }
        match spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize)? {
            Instr::PickFromZone {
                zone_owner, src, ..
            } => {
                let chooser = self.chooser();
                let owner = match zone_owner {
                    RelSeat::Actor => chooser,
                    RelSeat::Opponent => chooser.opponent(),
                };
                Some((owner, *src))
            }
            _ => None,
        }
    }

    /// True when the pending prompt is picking a card from the opponent's hand
    /// (`Instr::PickFromZone { zone_owner: Opponent, src: Hand, .. }`).
    pub fn is_opp_hand_pick_prompt(&self, spec: &MatchSpec) -> bool {
        self.prompt_pick_source(spec) == Some((self.chooser().opponent(), PickZone::Hand))
    }

    /// True when the pending prompt is switching an Active creature with a Benched one
    /// (`ChooseOpponentBenchSwitch`, `ChooseOwnBenchSwitch`, `Instr::SwitchActive`, or
    /// `Instr::SwitchActiveFiltered`).
    pub fn is_switch_active_prompt(&self, spec: &MatchSpec) -> bool {
        if self.phase() != Phase::AwaitPrompt {
            return false;
        }
        match PromptKind::from_u8(self.header.prompt_kind) {
            PromptKind::ChooseOpponentBenchSwitch | PromptKind::ChooseOwnBenchSwitch => true,
            PromptKind::VmChooseSlot => {
                let Some(frame) = self.top_frame() else {
                    return false;
                };
                ResumeTag::from_u8(frame.resume_tag) == ResumeTag::VmExec
                    && matches!(
                        spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize),
                        Some(Instr::SwitchActive { .. } | Instr::SwitchActiveFiltered { .. })
                    )
            }
            _ => false,
        }
    }

    /// True when the pending prompt is choosing the destination opposing slot of
    /// `Instr::MoveDamageCounters` (`stage == 2`).
    pub fn is_move_damage_target_prompt(&self, spec: &MatchSpec) -> bool {
        if self.phase() != Phase::AwaitPrompt
            || PromptKind::from_u8(self.header.prompt_kind) != PromptKind::VmChooseSlot
        {
            return false;
        }
        let Some(frame) = self.top_frame() else {
            return false;
        };
        ResumeTag::from_u8(frame.resume_tag) == ResumeTag::VmExec
            && frame.stage == 2
            && matches!(
                spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize),
                Some(Instr::MoveDamageCounters { .. })
            )
    }

    /// True when the pending prompt is choosing how many damage counters to move for
    /// `Instr::MoveDamageCounters` (`stage == 3`).
    pub fn is_move_damage_count_prompt(&self, spec: &MatchSpec) -> bool {
        if self.phase() != Phase::AwaitPrompt
            || PromptKind::from_u8(self.header.prompt_kind) != PromptKind::VmChooseCount
        {
            return false;
        }
        let Some(frame) = self.top_frame() else {
            return false;
        };
        ResumeTag::from_u8(frame.resume_tag) == ResumeTag::VmExec
            && frame.stage == 3
            && matches!(
                spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize),
                Some(Instr::MoveDamageCounters { .. })
            )
    }

    /// When the pending prompt is choosing an opposing board slot from which to
    /// discard an attached energy (`ChooseOpponentEnergyDiscard` or `Instr::DiscardOppEnergy`),
    /// returns `Some(special_only)`.
    pub fn opp_energy_discard_host_special_only(&self, spec: &MatchSpec) -> Option<bool> {
        if self.phase() != Phase::AwaitPrompt {
            return None;
        }
        match PromptKind::from_u8(self.header.prompt_kind) {
            PromptKind::ChooseOpponentEnergyDiscard => Some(false),
            PromptKind::VmChooseSlot => {
                let frame = self.top_frame()?;
                if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec {
                    return None;
                }
                match spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize)? {
                    Instr::DiscardOppEnergy { special_only } => Some(*special_only),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Distinct attached energy definitions on `slot` (canonical ascending `CardDefId` order).
    pub fn distinct_attached_energy_defs_on_slot(
        &self,
        spec: &MatchSpec,
        slot: usize,
        special_only: bool,
        out: &mut [CardDefId; MAX_CARDS],
    ) -> usize {
        let n = self.distinct_attached_energy_defs_filtered(spec, slot, special_only, out);
        out[..n].sort_unstable_by_key(|d| d.0);
        n
    }

    /// True when the pending prompt is choosing an attached energy card on an
    /// already-selected opposing host (`Instr::DiscardOppEnergy`).
    pub fn is_opp_energy_discard_card_prompt(&self, spec: &MatchSpec) -> bool {
        if self.phase() != Phase::AwaitPrompt
            || PromptKind::from_u8(self.header.prompt_kind) != PromptKind::VmChooseCardDef
        {
            return false;
        }
        let Some(frame) = self.top_frame() else {
            return false;
        };
        ResumeTag::from_u8(frame.resume_tag) == ResumeTag::VmExec
            && matches!(
                spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize),
                Some(Instr::DiscardOppEnergy { .. })
            )
    }

    /// Selection bounds `(min_count, max_count, selected_count, ordered)` for
    /// multi-pick or bounded prompts (`None` for single-choice / main prompts).
    pub fn prompt_selection_bounds(&self, spec: &MatchSpec) -> Option<(u8, u8, u8, bool)> {
        if self.phase() != Phase::AwaitPrompt && self.phase() != Phase::SetupChooseBench {
            return None;
        }
        match PromptKind::from_u8(self.header.prompt_kind) {
            PromptKind::SetupBench => {
                let seat = self.chooser();
                let limit = self.bench_limit(seat);
                let placed = (0..usize::from(limit))
                    .filter(|&k| self.board[crate::bench_slot(seat, k)].is_occupied())
                    .count() as u8;
                let mut basics_in_hand = 0u8;
                let mut cur = self.piles[crate::hand_pile(seat)].head;
                while cur != NONE_U8 {
                    if spec.def_of(CardId(cur)).is_basic_creature() {
                        basics_in_hand = basics_in_hand.saturating_add(1);
                    }
                    cur = self.cards[cur as usize].next;
                }
                let max = limit
                    .saturating_sub(placed)
                    .min(basics_in_hand)
                    .saturating_add(placed)
                    .max(1);
                Some((0, max, placed, false))
            }
            PromptKind::ChooseDeckSearchCard => {
                let frame = self.top_frame()?;
                let selected = frame.flags[4];
                let min = frame.flags[2].saturating_add(selected);
                let max = frame.flags[1].saturating_add(selected);
                Some((min, max, selected, false))
            }
            PromptKind::VmChooseCardDef => {
                let frame = self.top_frame()?;
                if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec {
                    return None;
                }
                match spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize)? {
                    Instr::PickFromZone { dest, .. } => Some((
                        frame.flags[5],
                        frame.flags[6],
                        frame.flags[4],
                        *dest == PickDest::ActorTopDeckOrdered,
                    )),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Physical source card of the effect that raised the pending prompt, when
    /// its frame records one (VM programs, optional triggers, deck searches,
    /// top-deck splits, and trainer switch/hammer prompts).
    pub(crate) fn prompt_effect_source(&self) -> Option<CardId> {
        if self.phase() != Phase::AwaitPrompt {
            return None;
        }
        let frame = self.top_frame()?;
        matches!(
            ResumeTag::from_u8(frame.resume_tag),
            ResumeTag::VmExec
                | ResumeTag::VmConfirmTrigger
                | ResumeTag::DeckSearchHand
                | ResumeTag::DeckSearchBench
                | ResumeTag::TopDeckSplit
                | ResumeTag::TrainerSwitchOpp
                | ResumeTag::TrainerHammerDiscardSlot
                | ResumeTag::TrainerHammerDiscardCard
        )
        .then_some(CardId(frame.source_card))
        .filter(|c| c.0 < self.header.card_count)
    }

    /// Seat whose pile is targeted by a pending `ShuffleDeck` or `ShuffleHandToBottom` chance node.
    pub(crate) fn pending_shuffle_seat(&self) -> Seat {
        let Some(frame) = self.top_frame() else {
            return self.active_seat();
        };
        if ResumeTag::from_u8(frame.resume_tag) == ResumeTag::VmExec {
            Seat::from_u8(frame.flags[4])
        } else {
            Seat::from_u8(frame.actor_seat)
        }
    }
}
