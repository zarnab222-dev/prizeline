//! Retreat-cost oracle: the pre-fusion `effective_retreat_cost` (four separate host-effect
//! passes, one saturating step per passive), kept verbatim as an independent reference for
//! randomized boards that random play almost never reaches.

use super::*;
use crate::bytecode::BoardFilter;
use crate::rng::{RngDomain, keyed_u64};
use crate::spec::{EnergyProvision, GatedPassive};
use crate::state::REVEAL_PUBLIC;

fn oracle_retreat_cost(st: &MatchState, spec: &MatchSpec, slot: usize) -> u8 {
    if !st.board[slot].is_occupied() {
        return 0;
    }
    let root_def = spec.def_of(CardId(st.board[slot].root_card));
    if (st
        .host_effects(spec, slot, |p| p == PassiveEffect::ZeroRetreatIfNoEnergy)
        .next()
        .is_some()
        && !st.slot_has_attached_energy(spec, slot, false))
        || st.attachments(slot).any(|c| {
            spec.def_of(c).energy_provision == EnergyProvision::ElementFreeRetreat(root_def.element)
        })
    {
        return 0;
    }
    let mut cost = root_def.retreat_cost;
    let owner = slot_owner(slot);
    let grant = |p| matches!(p, PassiveEffect::ZeroRetreatForBoardFilter { .. });
    let grants_free = |passive, source_seat| {
        matches!(passive, PassiveEffect::ZeroRetreatForBoardFilter { filter, both_players }
        if (source_seat == owner || both_players) && st.slot_matches_board_filter(spec, slot, filter))
    };
    if st
        .stadium_effects(spec, slot, grant)
        .any(|p| grants_free(p, Seat::from_u8(st.header.stadium_owner)))
        || (0..st.board.len())
            .filter(|&s| !st.root_is_concealed(s))
            .any(|s| st.root_effects(spec, s, grant).any(|p| grants_free(p, slot_owner(s))))
    {
        return 0;
    }
    if is_active_slot(slot) {
        for source in seat_slot_range(owner.opponent()) {
            if st.root_is_concealed(source) {
                continue;
            }
            for effect in st.root_effects(spec, source, |p| {
                matches!(p, PassiveEffect::IncreaseOppActiveRetreatWhileInPlay { .. })
            }) {
                if let PassiveEffect::IncreaseOppActiveRetreatWhileInPlay { amount } = effect {
                    cost = cost.saturating_add(amount);
                }
            }
        }
        for seat in [Seat::P0, Seat::P1] {
            let source = active_slot(seat);
            if !st.board[source].is_occupied() || st.root_is_concealed(source) {
                continue;
            }
            let increase = |p| matches!(p, PassiveEffect::RetreatCostIncreaseWhileActive { .. });
            for passive in st.host_effects(spec, source, increase) {
                if let PassiveEffect::RetreatCostIncreaseWhileActive { amount, both_actives } = passive
                    && (both_actives || owner != seat)
                {
                    cost = cost.saturating_add(amount);
                }
            }
        }
    }
    let reduction = |p| matches!(p, PassiveEffect::RetreatCostReduction { .. });
    for passive in st.host_effects(spec, slot, reduction) {
        if let PassiveEffect::RetreatCostReduction { amount } = passive {
            cost = cost.saturating_sub(amount);
        }
    }
    cost
}

struct Draw {
    seed: u64,
    trial: u64,
    ctr: u64,
}

impl Draw {
    fn below(&mut self, n: u64) -> u64 {
        self.ctr += 1;
        keyed_u64(self.seed, self.trial, RngDomain::DrawChoice, self.ctr) % n
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len() as u64) as usize]
    }
}

/// Retreat-relevant passives (plus the ability locks and tool shutdown that gate them),
/// with amounts that reach both small values and the `u8` saturation boundary.
fn creature_passive(d: &mut Draw) -> PassiveEffect {
    let filter = d.pick(&[BoardFilter::Any, BoardFilter::ActiveOnly, BoardFilter::BenchOnly, BoardFilter::Stage2]);
    match d.below(9) {
        0 => PassiveEffect::None,
        1 => PassiveEffect::ZeroRetreatIfNoEnergy,
        2 => PassiveEffect::RetreatCostIncreaseWhileActive {
            amount: d.pick(&[1, 2, 200, 255]),
            both_actives: d.below(2) == 0,
        },
        3 => PassiveEffect::RetreatCostReduction { amount: d.pick(&[1, 3, 60, 255]) },
        4 => PassiveEffect::IncreaseOppActiveRetreatWhileInPlay { amount: d.pick(&[1, 120, 255]) },
        5 => PassiveEffect::ZeroRetreatForBoardFilter { filter, both_players: d.below(2) == 0 },
        6 => PassiveEffect::LockAbilitiesWhileActive { filter, opp_active_only: d.below(2) == 0 },
        _ => PassiveEffect::RetreatCostIncreaseWhileActive { amount: d.pick(&[1, 255]), both_actives: true },
    }
}

fn gated(effect: PassiveEffect) -> Option<GatedPassive> {
    Some(GatedPassive { when: None, effect })
}

fn try_take(st: &mut MatchState, spec: &MatchSpec, seat: Seat, id: u16) -> Option<CardId> {
    let card = st.find_first_in_pile_by_def(spec, deck_pile(seat), CardDefId(id))?;
    st.remove_from_pile(deck_pile(seat), card);
    Some(card)
}

#[test]
fn fused_retreat_cost_matches_oracle_on_randomized_modifier_boards() {
    let base = expansion_spec(vec![]);
    let (mut checks, mut saturated, mut own_both, mut concealed_own_both, mut reduced) = (0, 0, 0, 0, 0);
    for trial in 0..4000u64 {
        let mut d = Draw { seed: 0x5E7E_A7C0, trial, ctr: 0 };
        let mut spec = base.clone();
        for def in [0usize, 1, 6] {
            spec.card_defs[def].retreat_cost = d.pick(&[0, 1, 2, 4, 250, 255]);
            spec.card_defs[def].passive = creature_passive(&mut d);
            spec.card_defs[def].second_passive = gated(creature_passive(&mut d)).filter(|_| d.below(2) == 0);
        }
        spec.card_defs[5].passive = creature_passive(&mut d);
        spec.card_defs[5].second_passive = gated(creature_passive(&mut d)).filter(|_| d.below(3) == 0);
        spec.card_defs[3].passive = d.pick(&[
            PassiveEffect::None,
            PassiveEffect::DisableAllToolsStadium,
            PassiveEffect::ZeroRetreatForBoardFilter { filter: BoardFilter::Stage2, both_players: true },
            PassiveEffect::ZeroRetreatForBoardFilter { filter: BoardFilter::ActiveOnly, both_players: false },
            PassiveEffect::LockAbilitiesByFilter { filter: BoardFilter::HasSpecies(12) },
        ]);
        spec.card_defs[4].energy_provision = d.pick(&[
            EnergyProvision::Standard,
            EnergyProvision::ElementFreeRetreat(Element::Fire),
            EnergyProvision::ElementFreeRetreat(Element::Water),
        ]);

        let mut st = ready_main_state(&spec, 3);
        for seat in [Seat::P0, Seat::P1] {
            for _ in 0..d.below(4) {
                let Some(slot) = st.first_empty_bench_slot(seat) else { break };
                if let Some(card) = try_take(&mut st, &spec, seat, d.pick(&[0, 1, 6])) {
                    st.place_basic_on_slot(slot, card, false);
                }
            }
            for id in [5u16, 2, 4, 2] {
                let slot = d.pick(&seat_slot_range(seat).collect::<Vec<_>>());
                if d.below(2) == 0 && st.board[slot].is_occupied() {
                    let zone = if id == 5 { Zone::AttachedTool } else { Zone::AttachedEnergy };
                    if let Some(card) = try_take(&mut st, &spec, seat, id) {
                        st.attach_card_to_slot(slot, card, zone);
                    }
                }
            }
        }
        if d.below(2) == 0
            && let Some(card) = try_take(&mut st, &spec, Seat::P1, 3)
        {
            st.play_stadium(&spec, d.pick(&[Seat::P0, Seat::P1]), card);
        }
        for slot in 0..st.board.len() {
            if st.board[slot].is_occupied() && d.below(6) == 0 {
                st.cards[st.board[slot].root_card as usize].reveal_mask &= !REVEAL_PUBLIC;
            }
        }

        let batched = st.effective_retreat_costs(&spec);
        for slot in 0..st.board.len() {
            let want = oracle_retreat_cost(&st, &spec, slot);
            assert_eq!(st.effective_retreat_cost(&spec, slot), want, "trial {trial} slot {slot}");
            assert_eq!(batched[slot], want, "batched trial {trial} slot {slot}");
            checks += 1;
            if !st.board[slot].is_occupied() {
                continue;
            }
            saturated += usize::from(want == u8::MAX);
            let has = |include: fn(PassiveEffect) -> bool| st.host_effects(&spec, slot, include).next().is_some();
            reduced += usize::from(want > 0 && has(|p| matches!(p, PassiveEffect::RetreatCostReduction { .. })));
            if is_active_slot(slot)
                && has(|p| matches!(p, PassiveEffect::RetreatCostIncreaseWhileActive { both_actives: true, .. }))
            {
                own_both += 1;
                concealed_own_both += usize::from(st.root_is_concealed(slot));
            }
        }
    }
    // The randomized boards must reach every branch the fusion touches.
    assert_eq!(checks, 4000 * 18);
    for (name, n) in [
        ("saturated", saturated),
        ("reduced", reduced),
        ("own both_actives", own_both),
        ("concealed own both_actives", concealed_own_both),
    ] {
        assert!(n > 0, "{name} never exercised");
    }
}
