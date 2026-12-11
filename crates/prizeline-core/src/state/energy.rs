//! Effective HP, energy units and providers, attack and retreat costs.

use super::*;

impl MatchState {
    /// Effective maximum HP of the occupied `slot` (printed HP plus Tool / Stadium modifiers).
    pub fn effective_hp(&self, spec: &MatchSpec, slot: usize) -> u16 {
        let root = spec.def_of(CardId(self.board[slot].root_card));
        let mut hp = i32::from(root.hp);
        for passive in self.host_effects(spec, slot, |p| {
            matches!(
                p,
                PassiveEffect::MaxHpBonus { .. }
                    | PassiveEffect::MaxHpBonusIfElement { .. }
                    | PassiveEffect::MaxHpBonusIfTrait { .. }
            )
        }) {
            match passive {
                PassiveEffect::MaxHpBonus { amount } => hp += i32::from(amount),
                PassiveEffect::MaxHpBonusIfTrait { trait_mask, amount }
                    if root.trait_mask & trait_mask != 0 => hp += i32::from(amount),
                PassiveEffect::MaxHpBonusIfElement { element, amount }
                    if element == root.element =>
                {
                    hp += i32::from(amount)
                }
                _ => {}
            }
        }
        for effect in self.stadium_effects(spec, slot, |p| {
            matches!(
                p,
                PassiveEffect::Stage2HpModifierStadium { .. }
                    | PassiveEffect::MaxHpModifierStadium { .. }
            )
        }) {
            match effect {
                PassiveEffect::Stage2HpModifierStadium { delta }
                    if root.stage == Some(Stage::Stage2) =>
                {
                    hp += i32::from(delta)
                }
                PassiveEffect::MaxHpModifierStadium { filter, delta }
                    if self.slot_matches_board_filter(spec, slot, filter) =>
                {
                    hp += i32::from(delta)
                }
                _ => {}
            }
        }
        hp.clamp(0, i32::from(u16::MAX)) as u16
    }

    /// Fixed, wildcard and pair-restricted Energy counts. The sum counts each unit once.
    pub fn attached_energy_pool(
        &self,
        spec: &MatchSpec,
        slot: usize,
    ) -> [u8; crate::spec::ENERGY_LANES] {
        let mut pool = [0u8; crate::spec::ENERGY_LANES];
        let mut doubled = None;
        for card in self.attachments(slot) {
            if self.cards[card.0 as usize].zone == Zone::AttachedEnergy as u8 {
                let (index, amount) = self.energy_units_cached(spec, slot, card, &mut doubled);
                pool[index] = pool[index].saturating_add(amount);
            }
        }
        pool
    }

    pub(crate) fn energy_units(&self, spec: &MatchSpec, slot: usize, card: CardId) -> (usize, u8) {
        self.energy_units_cached(spec, slot, card, &mut None)
    }

    /// Element mask of `BasicEnergyProvidesDouble` passives in effect on `owner`'s board.
    fn basic_energy_double_mask(&self, spec: &MatchSpec, owner: Seat) -> u16 {
        seat_slot_range(owner)
            .flat_map(|s| {
                self.root_effects(spec, s, |p| matches!(p, PassiveEffect::BasicEnergyProvidesDouble(_)))
            })
            .fold(0, |mask, p| match p {
                PassiveEffect::BasicEnergyProvidesDouble(e) => mask | (1 << e as u8),
                _ => mask,
            })
    }

    /// `energy_units` with `doubled` caching `basic_energy_double_mask` of `slot`'s owner
    /// across calls on the same board.
    fn energy_units_cached(
        &self,
        spec: &MatchSpec,
        slot: usize,
        card: CardId,
        doubled: &mut Option<u16>,
    ) -> (usize, u8) {
        let def = spec.def_of(card);
        match def.energy_provision {
            EnergyProvision::Standard => {
                let mut amt = def.energy_amount;
                if def.energy_kind == Some(EnergyKind::Basic) {
                    let mask = *doubled
                        .get_or_insert_with(|| self.basic_energy_double_mask(spec, slot_owner(slot)));
                    if mask & (1 << def.energy_provides as u8) != 0 {
                        amt = amt.saturating_mul(2);
                    }
                }
                (def.energy_provides as usize, amt)
            }
            EnergyProvision::AnyElement(n) => (Element::COUNT, n),
            EnergyProvision::TraitRestrictedDual { trait_mask, elem_a, elem_b } => {
                let valid = spec.def_of(CardId(self.board[slot].root_card)).trait_mask & trait_mask != 0;
                (crate::spec::energy_pair_lane(elem_a, elem_b), if valid { 2 } else { 0 })
            }
            EnergyProvision::BasicHostAnyElement if spec.def_of(CardId(self.board[slot].root_card)).is_basic_creature() => (Element::COUNT, 1),
            EnergyProvision::BasicHostAnyElement | EnergyProvision::ReturnAfterHostAttackDiscard => (Element::Colorless as usize, 1),
            EnergyProvision::ElementConditionShield(e) | EnergyProvision::ElementFreeRetreat(e)
            | EnergyProvision::ElementBenchDamageShield(e)
            | EnergyProvision::ElementActiveDamageBonus { element: e, .. } => (e as usize, 1),
            EnergyProvision::Stage2AnyDual
                if spec.def_of(CardId(self.board[slot].root_card)).stage == Some(Stage::Stage2) =>
            {
                (Element::COUNT, 2)
            }
            EnergyProvision::Stage2AnyDual => (Element::Colorless as usize, 1),
            EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard => {
                let evolved = matches!(
                    spec.def_of(CardId(self.board[slot].root_card)).stage,
                    Some(Stage::Stage1 | Stage::Stage2)
                );
                (Element::Colorless as usize, if evolved { 3 } else { 1 })
            }
        }
    }

    pub(crate) fn energy_provides_element(&self, spec: &MatchSpec, slot: usize, card: CardId, element: Element) -> bool {
        let (lane, amount) = self.energy_units(spec, slot, card);
        amount > 0 && (crate::spec::energy_lane_mask(lane) & (1 << element as u8)) != 0
    }

    pub(crate) fn energy_units_matching(&self, spec: &MatchSpec, slot: usize, elements: &[Element]) -> u16 {
        let mask = elements.iter().fold(0u16, |mask, &e| mask | (1 << e as u8));
        let mut doubled = None;
        self.attachments(slot)
            .filter(|c| self.cards[c.0 as usize].zone == Zone::AttachedEnergy as u8)
            .map(|c| self.energy_units_cached(spec, slot, c, &mut doubled))
            .filter(|&(lane, _)| mask == 0 || crate::spec::energy_lane_mask(lane) & mask != 0)
            .map(|(_, n)| u16::from(n))
            .sum()
    }

    pub(crate) fn energy_accepts_host(&self, spec: &MatchSpec, slot: usize, energy: &crate::CardDef) -> bool {
        self.board[slot].is_occupied() && !matches!(energy.energy_provision,
            EnergyProvision::TraitRestrictedDual { trait_mask, .. }
            if spec.def_of(CardId(self.board[slot].root_card)).trait_mask & trait_mask == 0)
    }

    pub(crate) fn discard_invalid_energy(&mut self, spec: &MatchSpec, slot: usize) {
        let mut cur = self.board[slot].attach_head;
        while cur != NONE_U8 {
            let card = CardId(cur);
            let row = self.cards[cur as usize];
            cur = row.next;
            if row.zone == Zone::AttachedEnergy as u8 && !self.energy_accepts_host(spec, slot, spec.def_of(card)) {
                self.detach_card_from_slot(slot, card);
                self.push_pile_back(discard_pile(Seat::from_u8(row.owner)), card, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
            }
        }
    }

    /// Total attached Energy units on `slot` (0 for an empty slot).
    pub(crate) fn attached_energy_units(&self, spec: &MatchSpec, slot: usize) -> u8 {
        if !self.board[slot].is_occupied() {
            return 0;
        }
        self.attached_energy_pool(spec, slot)
            .iter()
            .copied()
            .fold(0u8, u8::saturating_add)
    }

    /// Prize cards `seat`'s opponent has already taken.
    pub(crate) fn opp_prizes_taken(&self, seat: Seat) -> u8 {
        self.header
            .prizes_per_seat
            .saturating_sub(self.piles[prize_pile(seat.opponent())].len)
    }

    /// Printed attacks first, then those of each card beneath the root in stack order.
    pub fn attack_sources<'a>(
        &'a self,
        spec: &'a MatchSpec,
        slot: usize,
    ) -> impl Iterator<Item = CardId> + 'a {
        let inherit = self.board[slot].evo_head != NONE_U8
            && seat_slot_range(slot_owner(slot)).any(|s| {
                !self.root_is_concealed(s)
                    && self
                        .root_effects(spec, s, |p| p == PassiveEffect::CanUsePreEvolutionAttacks)
                        .next()
                        .is_some()
            });
        let bench = !self.root_is_concealed(slot)
            && self
                .root_effects(spec, slot, |p| p == PassiveEffect::CanUseOwnBenchAttacks)
                .next()
                .is_some();
        let mut next = self.board[slot].root_card;
        let mut under = self.board[slot].evo_head;
        std::iter::from_fn(move || {
            if next == NONE_U8 { return None; }
            let card = CardId(next);
            next = if inherit { under } else { NONE_U8 };
            if next != NONE_U8 { under = self.cards[next as usize].next; }
            Some(card)
        }).chain(seat_slot_range(slot_owner(slot)).skip(1)
            .filter(move |&s| bench && s != slot && self.board[s].is_occupied() && !self.root_is_concealed(s))
            .map(|s| CardId(self.board[s].root_card)))
    }

    pub(crate) fn attack_at(&self, spec: &MatchSpec, slot: usize, ordinal: usize) -> Option<crate::AttackDef> {
        let source = self.attack_sources(spec, slot).nth(ordinal / 2)?;
        spec.def_of(source).attacks[ordinal % 2]
    }

    /// Attack cost after continuous cost modifiers on the attacking `slot`.
    pub fn effective_attack_cost(
        &self,
        spec: &MatchSpec,
        slot: usize,
        cost: crate::spec::EnergyCost,
    ) -> crate::spec::EnergyCost {
        if !self.board[slot].is_occupied() {
            return cost;
        }
        let owner = slot_owner(slot);
        let traits = spec.def_of(CardId(self.board[slot].root_card)).trait_mask;
        let reduction = self.host_passives(spec, slot).map(|p| match p {
            PassiveEffect::AttackCostColorlessReductionPerOppPrizeTaken => self.opp_prizes_taken(owner),
            PassiveEffect::AttackCostReductionIfMorePrizes { colorless }
                if self.piles[prize_pile(owner)].len > self.piles[prize_pile(owner.opponent())].len => colorless,
            PassiveEffect::AttackCostReductionForTrait { trait_mask, colorless }
            | PassiveEffect::HostAttackModifiersForTrait { trait_mask, colorless, .. }
                if traits & trait_mask != 0 => colorless,
            _ => 0,
        }).fold(0u8, u8::saturating_add);
        let specific: u8 = cost
            .specific
            .iter()
            .filter(|&&(elem, _)| elem != Element::Colorless)
            .map(|&(_, n)| n)
            .fold(0u8, u8::saturating_add);
        let colorless = cost.total.saturating_sub(specific);
        crate::spec::EnergyCost {
            total: cost.total - colorless.min(reduction),
            specific: cost.specific,
        }
    }

    pub(super) fn attack_cost_terms(
        &self,
        spec: &MatchSpec,
        slot: usize,
        ordinal: usize,
        mut cost: crate::EnergyCost,
    ) -> (crate::EnergyCost, u8) {
        use crate::spec::CostScope;
        let modifiers = |p| {
            matches!(
                p,
                PassiveEffect::AttackCostModifier { .. } | PassiveEffect::AttackCostOverride { .. }
            )
        };
        let mut delta = 0i16;
        let mut virtual_units = 0u8;
        let mut ignore_colorless = false;
        let stadium = (self.header.stadium_card != NONE_U8)
            .then_some(CardId(self.header.stadium_card))
            .into_iter()
            .flat_map(|card| self.gated_effects(spec, card, slot, modifiers));
        for effect in self.host_effects(spec, slot, modifiers).chain(stadium) {
            match effect {
                PassiveEffect::AttackCostOverride {
                    attack_slot,
                    cost: replacement,
                } if ordinal == usize::from(attack_slot) => cost = replacement,
                PassiveEffect::AttackCostModifier {
                    scope,
                    colorless_delta,
                    any_type_reduction,
                    ignore_colorless: ignore,
                } if matches!(scope, CostScope::Host)
                    || matches!(scope,CostScope::Stadium(f) if self.slot_matches_board_filter(spec,slot,f)) =>
                {
                    delta += i16::from(colorless_delta);
                    virtual_units = virtual_units.saturating_add(any_type_reduction);
                    ignore_colorless |= ignore;
                }
                _ => {}
            }
        }
        let specific = cost
            .specific
            .iter()
            .filter(|(e, _)| *e != Element::Colorless)
            .fold(0u8, |sum, (_, n)| sum.saturating_add(*n));
        let colorless = i16::from(cost.total.saturating_sub(specific));
        cost.total = specific.saturating_add(if ignore_colorless {
            0
        } else {
            (colorless + delta).clamp(0, 255) as u8
        });
        (self.effective_attack_cost(spec, slot, cost), virtual_units)
    }

    pub fn attack_cost_met(
        &self,
        spec: &MatchSpec,
        slot: usize,
        ordinal: usize,
        cost: crate::EnergyCost,
        pool: &[u8; crate::spec::ENERGY_LANES],
    ) -> bool {
        let (cost, units) = self.attack_cost_terms(spec, slot, ordinal, cost);
        if units == 0 {
            return cost.is_satisfied_by_pool(pool);
        }
        // Each waived requirement acts as one independently assignable wildcard.
        let mut provided = *pool;
        provided[Element::COUNT] = provided[Element::COUNT].saturating_add(units);
        cost.is_satisfied_by_pool(&provided)
    }

    pub(crate) fn attack_cost_total(
        &self,
        spec: &MatchSpec,
        slot: usize,
        ordinal: usize,
        cost: crate::EnergyCost,
    ) -> u8 {
        let (cost, units) = self.attack_cost_terms(spec, slot, ordinal, cost);
        cost.total.saturating_sub(units)
    }

    /// End-of-turn sweep (before the between-turns Checkup): discard every attached copy of an
    /// `EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard` Energy. Copies are only
    /// ever attached during the current turn, because each turn end removes all of them.
    /// Sweep end-of-turn-discard Energy attached anywhere on the `ending` player's board to
    /// each card's owner's discard. Copies on the opponent's board stay until the end of
    /// the opponent's own turn, whoever owns them.
    pub(crate) fn discard_end_of_turn_energy(&mut self, spec: &MatchSpec, ending: Seat) {
        for slot in seat_slot_range(ending) {
            let mut cur = self.board[slot].attach_head;
            while cur != NONE_U8 {
                let next = self.cards[cur as usize].next;
                if self.cards[cur as usize].zone == Zone::AttachedEnergy as u8
                    && spec.def_of(CardId(cur)).energy_provision
                        == EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard
                {
                    self.detach_card_from_slot(slot, CardId(cur));
                    let owner = Seat::from_u8(self.cards[cur as usize].owner);
                    self.push_pile_back(
                        discard_pile(owner),
                        CardId(cur),
                        Zone::Discard,
                        REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                    );
                }
                cur = next;
            }
        }
    }

    /// Collect distinct Energy `CardDefId`s attached to `slot` into a small stack buffer.
    pub(crate) fn distinct_attached_energy_defs(
        &self,
        spec: &MatchSpec,
        slot: usize,
        out: &mut [CardDefId; MAX_CARDS],
    ) -> usize {
        self.distinct_attached_energy_defs_filtered(spec, slot, false, out)
    }

    /// Collect distinct attached Energy `CardDefId`s on `slot`, optionally restricted to Special Energy.
    pub(crate) fn distinct_attached_energy_defs_filtered(
        &self,
        spec: &MatchSpec,
        slot: usize,
        special_only: bool,
        out: &mut [CardDefId; MAX_CARDS],
    ) -> usize {
        let mut n = 0usize;
        let mut cur = self.board[slot].attach_head;
        while cur != NONE_U8 {
            if self.cards[cur as usize].zone == Zone::AttachedEnergy as u8 {
                let def = spec.def_of(CardId(cur));
                if !special_only || def.energy_kind == Some(EnergyKind::Special) {
                    let d = def.id;
                    if !out[..n].contains(&d) {
                        out[n] = d;
                        n += 1;
                    }
                }
            }
            cur = self.cards[cur as usize].next;
        }
        out[..n].sort_unstable();
        n
    }

    /// Continuous board query for ACE SPEC lock: true when either a lasting
    /// `EffectKind::AceSpecLock` is active on `seat` OR the opponent controls any
    /// board creature with `PassiveEffect::LockOpponentAceSpecWhileToolAttached`
    /// that currently has a Tool attached.
    pub(crate) fn is_ace_spec_locked(&self, spec: &MatchSpec, seat: Seat) -> bool {
        if self.has_lasting_effect(EffectKind::AceSpecLock, seat, 0) {
            return true;
        }
        let opp = seat.opponent();
        seat_slot_range(opp).any(|s| {
            self.board[s].is_occupied()
                && self.slot_has_tool(s)
                && self.root_effects(spec, s, |p| p == PassiveEffect::LockOpponentAceSpecWhileToolAttached).next().is_some()
        })
    }

    pub(crate) fn find_attached_energy_by_def(
        &self,
        spec: &MatchSpec,
        slot: usize,
        def_id: CardDefId,
    ) -> Option<CardId> {
        let mut cur = self.board[slot].attach_head;
        while cur != NONE_U8 {
            if self.cards[cur as usize].zone == Zone::AttachedEnergy as u8
                && spec.def_id_of(CardId(cur)) == def_id
            {
                return Some(CardId(cur));
            }
            cur = self.cards[cur as usize].next;
        }
        None
    }

    /// Effective retreat cost of `slot`, accounting for Tool continuous modifiers.
    pub fn effective_retreat_cost(&self, spec: &MatchSpec, slot: usize) -> u8 {
        self.retreat_cost_with(spec, slot, |grants_free| {
            (0..self.board.len())
                .filter(|&s| !self.root_is_concealed(s))
                .any(|s| {
                    self.root_effects(spec, s, is_zero_retreat_grant)
                        .any(|p| grants_free(p, slot_owner(s)))
                })
        })
    }

    /// `effective_retreat_cost` of every board slot, scanning the board roots'
    /// `ZeroRetreatForBoardFilter` grants once instead of once per slot.
    pub fn effective_retreat_costs(&self, spec: &MatchSpec) -> [u8; MAX_BOARD_SLOTS] {
        // At most two passives per root.
        let mut grants = [(PassiveEffect::None, Seat::P0); 2 * MAX_BOARD_SLOTS];
        let mut n = 0;
        for s in (0..self.board.len()).filter(|&s| !self.root_is_concealed(s)) {
            for p in self.root_effects(spec, s, is_zero_retreat_grant) {
                grants[n] = (p, slot_owner(s));
                n += 1;
            }
        }
        let grants = &grants[..n];
        std::array::from_fn(|slot| {
            self.retreat_cost_with(spec, slot, |grants_free| {
                grants.iter().any(|&(p, seat)| grants_free(p, seat))
            })
        })
    }

    /// Retreat cost of `slot`; `board_grants_free` reports whether any board
    /// root's `ZeroRetreatForBoardFilter` grant (by its source seat) applies.
    fn retreat_cost_with(
        &self,
        spec: &MatchSpec,
        slot: usize,
        board_grants_free: impl FnOnce(&dyn Fn(PassiveEffect, Seat) -> bool) -> bool,
    ) -> u8 {
        if !self.board[slot].is_occupied() {
            return 0;
        }
        let root_def = spec.def_of(CardId(self.board[slot].root_card));
        let owner = slot_owner(slot);
        // One pass over `slot`'s own host effects collects every modifier it carries.
        // Every query here is `&self`-pure, so evaluation order cannot change the result.
        let own = |p| {
            matches!(
                p,
                PassiveEffect::ZeroRetreatIfNoEnergy
                    | PassiveEffect::RetreatCostIncreaseWhileActive { both_actives: true, .. }
                    | PassiveEffect::RetreatCostReduction { .. }
            )
        };
        let (mut free_if_no_energy, mut own_increase, mut reduction) = (false, 0u32, 0u32);
        for p in self.host_effects(spec, slot, own) {
            match p {
                PassiveEffect::ZeroRetreatIfNoEnergy => free_if_no_energy = true,
                PassiveEffect::RetreatCostIncreaseWhileActive { amount, .. } => own_increase += u32::from(amount),
                PassiveEffect::RetreatCostReduction { amount } => reduction += u32::from(amount),
                _ => {}
            }
        }
        if (free_if_no_energy && !self.slot_has_attached_energy(spec, slot, false))
            || self.attachments(slot).any(|c| spec.def_of(c).energy_provision == EnergyProvision::ElementFreeRetreat(root_def.element))
        { return 0; }
        let grants_free = |passive, source_seat| {
            matches!(passive, PassiveEffect::ZeroRetreatForBoardFilter { filter, both_players }
            if (source_seat == owner || both_players) && self.slot_matches_board_filter(spec, slot, filter))
        };
        if self
            .stadium_effects(spec, slot, is_zero_retreat_grant)
            .any(|p| grants_free(p, Seat::from_u8(self.header.stadium_owner)))
            || board_grants_free(&grants_free)
        {
            return 0;
        }
        // Saturating `u8` additions commute, as do the subtractions applied after them,
        // so adding (subtracting) each pass's clamped sum is exact.
        let clamp = |n: u32| u8::try_from(n).unwrap_or(u8::MAX);
        let mut cost = root_def.retreat_cost;
        if is_active_slot(slot) {
            for source in seat_slot_range(owner.opponent()) {
                if self.root_is_concealed(source) {continue;}
                for effect in self.root_effects(spec,source,|p|matches!(p,PassiveEffect::IncreaseOppActiveRetreatWhileInPlay{..})) {
                    if let PassiveEffect::IncreaseOppActiveRetreatWhileInPlay{amount}=effect {cost=cost.saturating_add(amount);}
                }
            }
            // `slot` is its owner's Active, so its own `both_actives` increases came from
            // the pass above; the opposing Active's increases always apply.
            if !self.root_is_concealed(slot) {
                cost = cost.saturating_add(clamp(own_increase));
            }
            let source = active_slot(owner.opponent());
            if self.board[source].is_occupied() && !self.root_is_concealed(source) {
                let increase = |p| matches!(p, PassiveEffect::RetreatCostIncreaseWhileActive { .. });
                for passive in self.host_effects(spec, source, increase) {
                    if let PassiveEffect::RetreatCostIncreaseWhileActive { amount, .. } = passive {
                        cost = cost.saturating_add(amount);
                    }
                }
            }
        }
        cost.saturating_sub(clamp(reduction))
    }
}

fn is_zero_retreat_grant(p: PassiveEffect) -> bool {
    matches!(p, PassiveEffect::ZeroRetreatForBoardFilter { .. })
}
