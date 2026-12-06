use crate::state::reveal_bit_for;
use crate::*;

pub(crate) const fn trainer(id: CardDefId, species: u16, kind: TrainerKind) -> CardDef {
    CardDef {
        supertype: Supertype::Trainer,
        trainer_kind: Some(kind),
        energy_kind: None,
        energy_amount: 0,
        ..CardDef::basic_energy(id, species, Element::Colorless)
    }
}

pub(crate) const fn attack(cost: EnergyCost, base_damage: u16, effect: AttackEffect) -> AttackDef {
    AttackDef {
        usable_turn_one_going_first: false,
        cost,
        base_damage,
        effect,
        program: None,
    }
}

pub(crate) const fn choose_def(id: u16) -> Action {
    Action::ChooseCardDef {
        def_id: CardDefId(id),
    }
}

pub(crate) const fn choose_slot(slot: u8) -> Action {
    Action::ChooseSlot { slot }
}

#[track_caller]
pub(crate) fn act(state: &mut MatchState, spec: &MatchSpec, action: Action) {
    state.apply_action(spec, action).unwrap();
}

#[track_caller]
pub(crate) fn resolve_chance(state: &mut MatchState, spec: &MatchSpec, outcome: u16) {
    state.apply_chance(spec, outcome).unwrap();
}

pub(crate) enum RevealPick {
    Public,
    Private,
}

pub(crate) fn pick_from_zone(
    src: PickZone,
    filter: CardFilter,
    count: core::ops::RangeInclusive<u8>,
    dest: PickDest,
    reveal: RevealPick,
) -> Instr {
    Instr::PickFromZone {
        zone_owner: RelSeat::Actor,
        src,
        filter,
        min: *count.start(),
        max: *count.end(),
        distinct_elements: false,
        dest,
        reveal_public: matches!(reveal, RevealPick::Public),
    }
}

#[track_caller]
pub(crate) fn take_from_deck(
    state: &mut MatchState,
    spec: &MatchSpec,
    seat: Seat,
    id: u16,
) -> CardId {
    let pile = deck_pile(seat);
    let card = state
        .find_first_in_pile_by_def(spec, pile, CardDefId(id))
        .expect("fixture card in deck");
    state.remove_from_pile(pile, card);
    card
}

#[track_caller]
pub(crate) fn move_def_deck_to_hand(
    state: &mut MatchState,
    spec: &MatchSpec,
    seat: Seat,
    id: CardDefId,
) {
    let card = take_from_deck(state, spec, seat, id.0);
    state.push_pile_back(hand_pile(seat), card, Zone::Hand, reveal_bit_for(seat));
}

#[track_caller]
pub(crate) fn move_def_deck_to_discard(
    state: &mut MatchState,
    spec: &MatchSpec,
    seat: Seat,
    id: CardDefId,
) {
    let card = take_from_deck(state, spec, seat, id.0);
    state.push_discard(seat, card);
}

#[track_caller]
pub(crate) fn place_from_deck(
    state: &mut MatchState,
    spec: &MatchSpec,
    seat: Seat,
    id: u16,
    slot: usize,
) {
    let card = take_from_deck(state, spec, seat, id);
    state.place_basic_on_slot(slot, card, false);
}

#[track_caller]
pub(crate) fn attach_from_deck(
    state: &mut MatchState,
    spec: &MatchSpec,
    seat: Seat,
    id: u16,
    slot: usize,
) {
    let card = take_from_deck(state, spec, seat, id);
    let zone = if spec.def_of(card).supertype == Supertype::Energy {
        Zone::AttachedEnergy
    } else {
        Zone::AttachedTool
    };
    state.attach_card_to_slot(slot, card, zone);
}

pub(crate) fn enter_main(state: &mut MatchState, seat: Seat, turn: u16) {
    state.header.turn = turn;
    state.header.active_seat = seat as u8;
    state.header.chooser = seat as u8;
    state.header.phase = Phase::Main as u8;
    state.header.prompt_kind = PromptKind::MainAction as u8;
    state.header.chance_kind = ChanceKind::None as u8;
}

pub(crate) fn mirrored_spec(
    format: FormatConfig,
    defs: Vec<CardDef>,
    programs: Vec<CompiledProgram>,
    deck: &[CardDefId],
) -> Result<MatchSpec, &'static str> {
    MatchSpec::with_programs(format, defs, programs, deck, deck)
}

#[track_caller]
pub(crate) fn assert_opp_noninterference(state: &MatchState, spec: &MatchSpec, viewer: Seat) {
    for seed in [3, 41, 977] {
        let copy = state.clone_with_permuted_hidden(spec, viewer, seed);
        copy.verify_invariants().unwrap();
        assert_eq!(
            state.player_view(spec, viewer),
            copy.player_view(spec, viewer)
        );
    }
}

#[track_caller]
pub(crate) fn selection_step(state: &mut MatchState, spec: &MatchSpec, action: Action) {
    assert_opp_noninterference(state, spec, Seat::P0);
    assert_opp_noninterference(state, spec, Seat::P1);
    state.apply_action(spec, action).unwrap();
    state.verify_invariants().unwrap();
}

pub(crate) fn pile_defs(state: &MatchState, spec: &MatchSpec, pile: usize) -> Vec<CardDefId> {
    state
        .pile_cards(pile)
        .map(|card| spec.def_id_of(card))
        .collect()
}
