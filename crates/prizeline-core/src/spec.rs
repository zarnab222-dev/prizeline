//! Immutable match specification and IP-free card/effect building blocks.
//!
//! Shared by both Tier 0a synthetic Micro-TCG and Standard cards. Zero heap
//! allocation happens inside the step loop once `MatchSpec` is constructed.

use crate::bytecode::DamageScale;
use crate::bytecode::{
    BoardFilter, CompiledProgram, Condition, Instr, PickDest, PickZone, ProgramId, RelSeat,
    TriggerDef,
};
use crate::{CardId, MAX_CARDS, RulesetVersion};
use std::sync::Arc;

/// Dense identifier for a unique card definition within a `MatchSpec`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(transparent)]
pub struct CardDefId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Supertype {
    Creature = 0,
    Trainer = 1,
    Energy = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Stage {
    Basic = 0,
    Stage1 = 1,
    Stage2 = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TrainerKind {
    Item = 0,
    Supporter = 1,
    Stadium = 2,
    Tool = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EnergyKind {
    Basic = 0,
    Special = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u8)]
pub enum Element {
    #[default]
    Colorless = 0,
    Grass = 1,
    Fire = 2,
    Water = 3,
    Lightning = 4,
    Psychic = 5,
    Fighting = 6,
    Darkness = 7,
    Metal = 8,
    Dragon = 9,
}

impl Element {
    pub const COUNT: usize = 10;
}

/// Filter predicate used by reusable deck/discard/hand search building blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardFilter {
    Pred(u16),
    Any,
    AnyCreature,
    BasicCreature {
        max_hp: Option<u16>,
    },
    BasicCreatureOfElement {
        element: Element,
    },
    StageCreature {
        stage: Stage,
    },
    EvolutionCreature,
    NonRuleBoxCreature,
    NonRuleBoxOrBasicEnergy,
    CreatureOrBasicEnergy,
    AnyTrainer,
    Item,
    Supporter,
    BasicEnergy,
    AnyEnergy,
    BasicEnergyOfElement(Element),
    /// Basic Energy card of either element.
    BasicEnergyOfEitherElement(Element, Element),
    BasicCreatureOrBasicEnergyOfElement(Element),
    /// Creature whose `trait_mask` intersects `0`, or Basic Energy of `1`.
    CreatureWithTraitOrBasicEnergyOfElement(u32, Element),
    /// Any creature of the specified element.
    CreatureOfElement(Element),
    /// Any Evolution (Stage 1 or Stage 2) creature of the specified element.
    EvolutionOfElement(Element),
    /// Creature of the specified element, or any Stadium card.
    CreatureOrStadiumOfElement(Element),
    /// Creature of the specified element, or Basic Energy of that same element.
    CreatureOrBasicEnergyOfElement(Element),
    /// Special Energy card.
    SpecialEnergy,
    /// Energy card providing the specified element (including wildcard Special Energy on qualifying hosts).
    EnergyProviding(Element),
    RuleBoxCreature,
    Tool,
    Stadium,
    HasTrait(u32),
    SameSpeciesAsSource,
    HasSpecies(u16),
    BasicCreatureWithTrait(u32),
    SupporterWithTrait(u32),
    CreatureWithTrait(u32),
    SupporterOrStadium,
    BasicCreatureMaxHpOfElement {
        element: Element,
        max_hp: u16,
    },
}

/// Reusable attack effect primitives (zero-alloc, `Copy`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttackEffect {
    None,
    /// Flip a coin; if heads, add `bonus_damage` to base attack damage.
    CoinFlipBonusDamage { bonus_damage: u16 },
    /// Deal `damage` to any single opponent creature (no W/R on bench).
    BenchSnipe { damage: u16 },
    /// Place `counters` damage counters across opponent's Benched creatures.
    DistributeBenchCounters { counters: u8 },
    /// Apply next-turn Item lock to opponent.
    LockOpponentItemsNextTurn,
    /// Switch attacker with one of its own Benched creatures (if bench non-empty).
    SwitchSelfWithBench,
    /// Confuse opponent's Active creature.
    ConfuseOpponentActive,
    /// Draw `count` cards after attack damage.
    DrawAfterAttack { count: u8 },
}

/// Energy cost specification (up to 3 specific elemental pairs + colorless remainder).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct EnergyCost {
    pub total: u8,
    /// Specific element requirements `(element, count)`.
    pub specific: [(Element, u8); 3],
}

impl EnergyCost {
    pub const FREE: Self = Self {
        total: 0,
        specific: [(Element::Colorless, 0); 3],
    };

    pub const fn colorless(total: u8) -> Self {
        Self {
            total,
            specific: [(Element::Colorless, 0); 3],
        }
    }

    pub const fn single(elem: Element, req: u8, extra_colorless: u8) -> Self {
        Self {
            total: req + extra_colorless,
            specific: [(elem, req), (Element::Colorless, 0), (Element::Colorless, 0)],
        }
    }

    pub const fn dual(e1: Element, c1: u8, e2: Element, c2: u8, extra_colorless: u8) -> Self {
        Self {
            total: c1 + c2 + extra_colorless,
            specific: [(e1, c1), (e2, c2), (Element::Colorless, 0)],
        }
    }

    pub const fn triple(
        e1: Element,
        c1: u8,
        e2: Element,
        c2: u8,
        e3: Element,
        c3: u8,
        extra_colorless: u8,
    ) -> Self {
        Self {
            total: c1 + c2 + c3 + extra_colorless,
            specific: [(e1, c1), (e2, c2), (e3, c3)],
        }
    }

    /// Check whether a pool of provided energy counts by `Element` satisfies this cost.
    /// Accumulates repeated elemental requirements before checking.
    pub fn is_satisfied_by(&self, provided: &[u8; Element::COUNT]) -> bool {
        self.satisfied_with_wildcards(provided, 0)
    }

    /// The first lanes hold fixed elements, followed by unrestricted units and
    /// lanes shared between pairs of elements. Each unit may be spent once.
    pub fn is_satisfied_by_pool(&self, pool: &[u8]) -> bool {
        if !(Element::COUNT + 1..=ENERGY_LANES).contains(&pool.len()) {
            return false;
        }
        if pool[Element::COUNT + 1..].iter().all(|&n| n == 0) {
            return self.satisfied_with_wildcards(
                pool[..Element::COUNT].try_into().expect("element lanes"),
                pool[Element::COUNT],
            );
        }
        if pool.iter().map(|&n| u16::from(n)).sum::<u16>() < u16::from(self.total) {
            return false;
        }
        // Hall's condition for the at most three typed demands. Every subset
        // must have at least its demand in distinct eligible units.
        (1..8).all(|subset| {
            let mut elements = 0u16;
            let mut required = 0u16;
            for (i, &(e, n)) in self.specific.iter().enumerate() {
                if subset & (1 << i) != 0 && e != Element::Colorless && n != 0 {
                    elements |= 1 << e as u8;
                    required += u16::from(n);
                }
            }
            let eligible: u16 = pool
                .iter()
                .enumerate()
                .filter(|&(lane, &n)| n != 0 && energy_lane_mask(lane) & elements != 0)
                .map(|(_, &n)| u16::from(n))
                .sum();
            eligible >= required
        })
    }

    pub fn satisfied_with_wildcards(
        &self,
        provided: &[u8; Element::COUNT],
        wild: u8,
    ) -> bool {
        let sum: u8 = provided.iter().copied().fold(0u8, u8::saturating_add);
        if sum.saturating_add(wild) < self.total {
            return false;
        }
        let mut required = [0u8; Element::COUNT];
        for &(elem, req) in &self.specific {
            if req > 0 && elem != Element::Colorless {
                required[elem as usize] = required[elem as usize].saturating_add(req);
            }
        }
        let deficit: u16 = (1..Element::COUNT)
            .map(|i| u16::from(required[i].saturating_sub(provided[i])))
            .sum();
        deficit <= u16::from(wild)
    }
}

pub const ENERGY_LANES: usize = Element::COUNT + 1 + Element::COUNT * (Element::COUNT - 1) / 2;

pub(crate) fn energy_pair_lane(a: Element, b: Element) -> usize {
    let low = (a as usize).min(b as usize);
    let high = (a as usize).max(b as usize);
    if low == high {
        low
    } else {
        Element::COUNT + 1 + high * (high - 1) / 2 + low
    }
}

pub(crate) fn energy_lane_mask(lane: usize) -> u16 {
    if lane < Element::COUNT {
        return 1 << lane;
    }
    if lane == Element::COUNT {
        return (1 << Element::COUNT) - 1;
    }
    let mut offset = lane - Element::COUNT - 1;
    for high in 1..Element::COUNT {
        if offset < high {
            return (1 << high) | (1 << offset);
        }
        offset -= high;
    }
    unreachable!("energy lane outside pool")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttackDef {
    pub usable_turn_one_going_first: bool,
    pub cost: EnergyCost,
    pub base_damage: u16,
    pub effect: AttackEffect,
    /// Optional compiled bytecode program overriding/extending `effect`.
    pub program: Option<ProgramId>,
}

/// Reusable Trainer / Ability effect primitives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimpleEffect {
    /// Draw `count` cards.
    Draw { count: u8 },
    /// Shuffle hand into deck, then draw `count` cards.
    ShuffleHandAndDraw { count: u8 },
    /// Search deck for `min_count..=max_count` cards matching `filter`, optionally
    /// emit a public reveal event, put into hand, then shuffle deck.
    SearchDeckToHand {
        filter: CardFilter,
        min_count: u8,
        max_count: u8,
        reveal_public: bool,
    },
    /// Search deck for `min_count..=max_count` matching Basic creatures, put onto bench, shuffle deck.
    SearchDeckToBench {
        filter: CardFilter,
        min_count: u8,
        max_count: u8,
    },
    /// Look at top `look` cards of deck, put 1 into hand, put rest on bottom of deck.
    TopDeckSplit { look: u8 },
    /// Switch 1 opponent Benched creature with opponent Active.
    SwitchOpponentActive,
    /// Flip a coin; if heads, discard 1 energy from an opponent creature.
    CoinFlipDiscardOppEnergy,
    /// Heal `amount` damage (multiple of 10) from own Active creature.
    HealActive { amount: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GatedPassive {
    pub when: Option<Condition>,
    pub effect: PassiveEffect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CostScope {
    Host,
    Stadium(BoardFilter),
}

/// Static continuous passive rules attached to a card in play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PassiveEffect {
    None,
    LockAbilitiesByFilter {
        filter: BoardFilter,
    },
    LockSelfKoAbilities,
    DisableAllToolsStadium,
    BlockDamageCounterMovement,
    PreventDamageFromOppRuleBox,
    PreventDamageFromOppWithAbility,
    PreventOppAttackEffects,
    MaxHpBonus {
        amount: u16,
    },
    MaxHpBonusIfElement {
        element: Element,
        amount: u16,
    },
    Stage2HpModifierStadium {
        delta: i16,
    },
    ExpandedBenchIfTeraInPlay {
        limit: u8,
    },
    AllowSameTurnEvolution {
        element: Element,
    },
    ZeroRetreatForBoardFilter {
        filter: BoardFilter,
        both_players: bool,
    },
    ReducePrizeTakenByOneOncePerGame,
    ActiveDamageBoostWhileCondition {
        cond: Condition,
        amount: u16,
    },
    WeaknessOverrideTo {
        target_element: Element,
        new_weakness: Element,
    },
    ClearAndPreventConditionsWithEnergyStadium,
    /// Prevent attack damage to own non-Rule-Box benched creatures.
    PreventBenchAttackDamageNonRuleBox,
    /// Prevent damage counters placed on any bench by opponent attacks/abilities (Stadium).
    PreventBenchCountersStadium,
    /// Reduce attached host's retreat cost by `amount`.
    RetreatCostReduction {
        amount: u8,
    },
    /// While this creature has a Tool attached, opponent cannot play ACE SPEC cards from hand.
    LockOpponentAceSpecWhileToolAttached,
    /// Host's attacks need `n` fewer Colorless Energy, where `n` is the number of Prize cards
    /// the host owner's opponent has taken (never below the attack's specific requirements).
    AttackCostColorlessReductionPerOppPrizeTaken,
    /// While this creature is in its owner's Active slot, matching creatures in play have no
    /// abilities: only the opponent's Active when `opp_active_only`, otherwise every slot on
    /// both boards except the host itself. Lock sources only yield to Stadium ability locks.
    LockAbilitiesWhileActive {
        filter: BoardFilter,
        opp_active_only: bool,
    },
    /// Tool passive: when the host's root matches `trait_mask` and is Knocked Out by damage from
    /// an opponent's attack, that opponent takes 1 fewer Prize card (every time).
    ReducePrizeTakenByOneForTrait {
        trait_mask: u32,
    },
    /// While the host is Active, the opponent's Active (or both Actives when `both_actives`)
    /// has its Retreat Cost increased by `amount` (applied before reductions).
    RetreatCostIncreaseWhileActive {
        amount: u8,
        both_actives: bool,
    },
    /// While this creature is in play, its owner's creatures whose `trait_mask` matches deal
    /// `amount` more attack damage to the opponent's Active (before Weakness/Resistance;
    /// stacks per source in play).
    DamageBoostForTrait {
        trait_mask: u32,
        amount: u16,
    },
    /// Prevent all attack damage done to this creature while it is on the Bench.
    PreventBenchDamageToSelf,
    /// While this creature is in play, opponent's creatures of `target_element` have Weakness `new_weakness`.
    OppWeaknessOverrideTo {
        target_element: Element,
        new_weakness: Element,
    },
    /// Prevent all effects of opponent's attacks (except damage) on host while host's element matches.
    PreventOppAttackEffectsIfElement {
        element: Element,
    },
    /// Prevent all effects of opponent's attacks and Abilities (except damage) done to this creature.
    PreventOppAttackAndAbilityEffects,
    /// Like `DamageBoostForTrait`, but excludes attackers sharing the boost source's species.
    DamageBoostForTraitExcludingSelf {
        trait_mask: u32,
        amount: u16,
    },
    /// While this creature is in play, each Basic Energy of `Element` attached to its owner's
    /// creatures provides 2 Energy units of that element (non-stacking across copies).
    BasicEnergyProvidesDouble(Element),
    /// Tool/creature passive: when the host's root does NOT match `excluded_host_trait`,
    /// reduce attack damage taken from attackers matching `attacker_trait` by `amount` (after W/R).
    DamageReductionFromTraitIfHostWithoutTrait {
        attacker_trait: u32,
        excluded_host_trait: u32,
        amount: u16,
    },
    /// Stadium passive: creatures of `element` on both boards take `amount` less damage from
    /// opponent's attacks (after W/R).
    DamageReductionForElementStadium {
        element: Element,
        amount: u16,
    },
    /// While a Stadium with `ClearAndPreventConditionsWithEnergyStadium` is in play,
    /// this creature may use an attack a second time during the same turn (after any KO/promotion).
    AllowSecondAttackWhileConditionShieldStadium,
    ZeroRetreatIfNoEnergy,
    DamageReductionFromAttacks {
        amount: u16,
    },
    DamageBoostForBoardFilter {
        filter: BoardFilter,
        amount: u16,
        non_stacking: bool,
        both_players: bool,
    },
    /// Attached host damage bonus, gated by both bodies' public characteristics.
    HostDamageBoostVsFilter {
        defender: BoardFilter,
        require_non_rule_box: bool,
        amount: u16,
    },
    PreventBenchDamageAndEffectsAll,
    PreventOppAttackEffectsForBoardFilter {
        filter: BoardFilter,
    },
    MaxHpBonusIfTrait {
        trait_mask: u32,
        amount: u16,
    },
    ExtraPoisonCheckupWhileActive {
        counters: u8,
    },
    /// Stadium passive: each Poisoned creature (both players) whose element differs from
    /// `exempt` takes `counters` more damage counters during Checkup.
    ExtraPoisonCheckupStadium {
        counters: u8,
        exempt: Element,
    },
    /// While this creature is in play (and its gate holds), its owner's creatures matching
    /// `filter` take `amount` less damage from opposing attacks after Weakness and Resistance.
    /// Does not stack: several sources reduce by the largest `amount` once.
    DamageReductionForOwnBoardFilter {
        filter: BoardFilter,
        amount: u16,
    },
    CheckupPlaceCountersOnAbilities {
        counters: u8,
    },
    LockOppItemsAndToolsWhileActive,
    CanUsePreEvolutionAttacks,
    AttackCostReductionForTrait {
        trait_mask: u32,
        colorless: u8,
    },
    /// Tool with simultaneous cost reduction and attack bonus for matching hosts.
    HostAttackModifiersForTrait {
        trait_mask: u32,
        colorless: u8,
        damage: u16,
    },
    AttackCostReductionIfMorePrizes {
        colorless: u8,
    },
    RequireBoardCountToAttack {
        filter: BoardFilter,
        min: u8,
    },
    PreventDamageFromOppBoardFilter(BoardFilter),
    MaxHpModifierStadium {
        filter: BoardFilter,
        delta: i16,
    },
    PreventBenchDamageAndEffectsToSelf,
    IncreaseOppActiveRetreatWhileInPlay {
        amount: u8,
    },
    CanUseOwnBenchAttacks,
    AttackCostModifier {
        scope: CostScope,
        colorless_delta: i8,
        any_type_reduction: u8,
        ignore_colorless: bool,
    },
    AttackCostOverride {
        attack_slot: u8,
        cost: EnergyCost,
    },
    ReducePrizeTakenForFilter {
        victim: BoardFilter,
        attacker: BoardFilter,
        non_stacking: bool,
    },
    CoinFlipPreventAttackDamage,
    CoinFlipSurviveKo {
        hp_left: u16,
    },
    EvolveIgnoringTimingWhileActive,
    RequireRelativeBoardCountToAttack {
        seat: RelSeat,
        filter: BoardFilter,
        min: u8,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AbilityDef {
    pub is_self_ko: bool,
    /// Optional once-per-turn named group bit (`0..32`); `None` = per-incarnation once/turn.
    pub named_group_bit: Option<u8>,
    pub unlimited_per_turn: bool,
    pub requires_opp_ko_last_turn: bool,
    pub effect: SimpleEffect,
    /// Optional compiled bytecode program overriding `effect`.
    pub program: Option<ProgramId>,
}

impl AbilityDef {
    pub const fn new(effect: SimpleEffect) -> Self {
        Self {
            effect,
            is_self_ko: false,
            named_group_bit: None,
            unlimited_per_turn: false,
            requires_opp_ko_last_turn: false,
            program: None,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnergyProvision {
    #[default]
    Standard,
    AnyElement(u8),
    Stage2AnyDual,
    /// Provides 3 Colorless units while the host root is a Stage 1/Stage 2 creature and
    /// 1 Colorless unit otherwise. Discarded at the end of its owner's turn: the ending
    /// player's attached copies are swept to their discard before Checkup.
    EvolutionTripleColorlessEndOfTurnDiscard,
    TraitRestrictedDual {
        trait_mask: u32,
        elem_a: Element,
        elem_b: Element,
    },
    BasicHostAnyElement,
    ElementConditionShield(Element),
    ElementFreeRetreat(Element),
    ElementBenchDamageShield(Element),
    ElementActiveDamageBonus {
        element: Element,
        amount: u16,
    },
    ReturnAfterHostAttackDiscard,
}

/// Complete IP-free definition of one card species in a `MatchSpec`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CardDef {
    pub id: CardDefId,
    /// Species identity used for evolution chains and copy limits.
    pub species_id: u16,
    pub supertype: Supertype,
    pub stage: Option<Stage>,
    pub evolves_from_species: Option<u16>,
    pub trainer_kind: Option<TrainerKind>,
    pub energy_kind: Option<EnergyKind>,
    pub element: Element,
    pub hp: u16,
    pub weakness: Option<Element>,
    pub resistance: Option<Element>,
    pub retreat_cost: u8,
    pub prize_value: u8,
    pub has_rule_box: bool,
    pub is_tera: bool,
    pub is_ace_spec: bool,
    pub energy_provides: Element,
    pub energy_provision: EnergyProvision,
    pub trait_mask: u32,
    pub stadium_ability: Option<AbilityDef>,
    pub energy_amount: u8,
    pub attacks: [Option<AttackDef>; 2],
    pub ability: Option<AbilityDef>,
    pub trainer_effect: Option<SimpleEffect>,
    /// Optional compiled bytecode program for Trainer cards.
    pub trainer_program: Option<ProgramId>,
    /// Optional reactive trigger hook (on-bench, on-evolve, on-attach, stadium, tool).
    pub trigger: Option<TriggerDef>,
    pub passive: PassiveEffect,
    pub passive_when: Option<Condition>,
    pub second_passive: Option<GatedPassive>,
    /// Stage 1 / Stage 2 creatures only: while this public `Condition` holds for the actor, a copy in
    /// hand may be put directly onto the actor's Bench during the Main phase
    /// (`Action::PlayBasicToBench`). It is not evolving and fires `OnBenchFromHand`.
    pub hand_bench_condition: Option<Condition>,
    /// Combined 2-card Stadium half: must be played together with a second distinct `CardDefId`
    /// sharing the same `species_id` from hand. Both cards occupy `Zone::Stadium` and discard together.
    pub setup_place_active: bool,
    pub enter_only_via_effect: bool,
    /// Alternative species accepted only for matching evolutions played from hand.
    pub evolution_alias: Option<(u16, CardFilter)>,
    pub allow_turn_one_first_supporter: bool,
    pub is_combined_stadium: bool,
}

impl CardDef {
    pub const fn basic_creature(id: CardDefId, species_id: u16, element: Element, hp: u16) -> Self {
        Self {
            supertype: Supertype::Creature,
            stage: Some(Stage::Basic),
            energy_kind: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            prize_value: 1,
            hp,
            ..Self::basic_energy(id, species_id, element)
        }
    }

    pub const fn basic_energy(id: CardDefId, species_id: u16, element: Element) -> Self {
        Self {
            id,
            species_id,
            supertype: Supertype::Energy,
            stage: None,
            evolves_from_species: None,
            trainer_kind: None,
            energy_kind: Some(EnergyKind::Basic),
            element,
            hp: 0,
            weakness: None,
            resistance: None,
            retreat_cost: 0,
            prize_value: 0,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: element,
            energy_amount: 1,
            attacks: [None, None],
            ability: None,
            trainer_effect: None,
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
        }
    }

    pub fn passives(&self) -> impl Iterator<Item = GatedPassive> {
        std::iter::once(GatedPassive {
            when: self.passive_when,
            effect: self.passive,
        })
        .chain(self.second_passive)
        .filter(|p| p.effect != PassiveEffect::None)
    }

    pub fn has_printed_ability(&self) -> bool {
        self.supertype == Supertype::Creature
            && (self.ability.is_some()
                || self.passives().next().is_some()
                || self.trigger.is_some()
                || self.hand_bench_condition.is_some()
                || self.setup_place_active
                || self.evolution_alias.is_some()
                || self.enter_only_via_effect)
    }

    pub fn matches_in(&self, spec: &MatchSpec, filter: CardFilter, source: Option<u16>) -> bool {
        if let CardFilter::Pred(id) = filter {
            spec.predicates
                .card_pred(id)
                .is_some_and(|p| p.matches(self))
        } else {
            self.matches_filter_from(filter, source)
        }
    }

    pub fn can_start_active(&self) -> bool {
        self.supertype == Supertype::Creature
            && !self.enter_only_via_effect
            && (self.is_basic_creature() || self.setup_place_active)
    }

    pub fn is_basic_creature(&self) -> bool {
        self.supertype == Supertype::Creature && self.stage == Some(Stage::Basic)
    }

    pub fn matches_filter(&self, filter: CardFilter) -> bool {
        self.matches_filter_from(filter, None)
    }

    pub fn matches_filter_from(&self, filter: CardFilter, source_species: Option<u16>) -> bool {
        match filter {
            CardFilter::Pred(_) => false, // Registry-backed predicates require matches_in.
            CardFilter::Any => true,
            CardFilter::AnyCreature => self.supertype == Supertype::Creature,
            CardFilter::BasicCreature { max_hp } => {
                self.is_basic_creature() && max_hp.is_none_or(|cap| self.hp <= cap)
            }
            CardFilter::BasicCreatureOfElement { element } => {
                self.is_basic_creature() && self.element == element
            }
            CardFilter::StageCreature { stage } => {
                self.supertype == Supertype::Creature && self.stage == Some(stage)
            }
            CardFilter::EvolutionCreature => {
                self.supertype == Supertype::Creature
                    && matches!(self.stage, Some(Stage::Stage1 | Stage::Stage2))
            }
            CardFilter::NonRuleBoxCreature => {
                self.supertype == Supertype::Creature && !self.has_rule_box
            }
            CardFilter::NonRuleBoxOrBasicEnergy => {
                (self.supertype == Supertype::Creature && !self.has_rule_box)
                    || (self.supertype == Supertype::Energy
                        && self.energy_kind == Some(EnergyKind::Basic))
            }
            CardFilter::CreatureOrBasicEnergy => {
                self.supertype == Supertype::Creature
                    || (self.supertype == Supertype::Energy
                        && self.energy_kind == Some(EnergyKind::Basic))
            }
            CardFilter::AnyTrainer => self.supertype == Supertype::Trainer,
            CardFilter::Item => {
                self.supertype == Supertype::Trainer && self.trainer_kind == Some(TrainerKind::Item)
            }
            CardFilter::Supporter => {
                self.supertype == Supertype::Trainer
                    && self.trainer_kind == Some(TrainerKind::Supporter)
            }
            CardFilter::BasicEnergy => {
                self.supertype == Supertype::Energy && self.energy_kind == Some(EnergyKind::Basic)
            }
            CardFilter::HasSpecies(id) => self.species_id == id,
            CardFilter::BasicCreatureWithTrait(mask) => self.is_basic_creature() && self.trait_mask & mask != 0,
            CardFilter::CreatureWithTrait(mask) => self.supertype == Supertype::Creature && self.trait_mask & mask != 0,
            CardFilter::SupporterWithTrait(mask) => self.trainer_kind == Some(TrainerKind::Supporter) && self.trait_mask & mask != 0,
            CardFilter::SupporterOrStadium => matches!(self.trainer_kind, Some(TrainerKind::Supporter | TrainerKind::Stadium)),
            CardFilter::BasicCreatureMaxHpOfElement { element, max_hp } => self.is_basic_creature() && self.element == element && self.hp <= max_hp,
            CardFilter::SameSpeciesAsSource => source_species == Some(self.species_id),
            CardFilter::HasTrait(mask) => self.trait_mask & mask != 0,
            CardFilter::RuleBoxCreature => self.supertype == Supertype::Creature && self.has_rule_box,
            CardFilter::Tool => self.trainer_kind == Some(TrainerKind::Tool),
            CardFilter::Stadium => self.trainer_kind == Some(TrainerKind::Stadium),
            CardFilter::BasicEnergyOfElement(elem) => {
                self.element == elem && self.energy_kind == Some(EnergyKind::Basic)
            }
            CardFilter::BasicEnergyOfEitherElement(a, b) => {
                (self.element == a || self.element == b)
                    && self.energy_kind == Some(EnergyKind::Basic)
            }
            CardFilter::BasicCreatureOrBasicEnergyOfElement(elem) => {
                self.element == elem
                    && (self.is_basic_creature() || self.energy_kind == Some(EnergyKind::Basic))
            }
            CardFilter::CreatureWithTraitOrBasicEnergyOfElement(mask, elem) => {
                (self.supertype == Supertype::Creature && self.trait_mask & mask != 0)
                    || (self.element == elem && self.energy_kind == Some(EnergyKind::Basic))
            }
            CardFilter::CreatureOfElement(elem) => {
                self.supertype == Supertype::Creature && self.element == elem
            }
            CardFilter::EvolutionOfElement(elem) => {
                self.supertype == Supertype::Creature
                    && matches!(self.stage, Some(Stage::Stage1 | Stage::Stage2))
                    && self.element == elem
            }
            CardFilter::CreatureOrStadiumOfElement(elem) => {
                (self.supertype == Supertype::Creature && self.element == elem)
                    || self.trainer_kind == Some(TrainerKind::Stadium)
            }
            CardFilter::CreatureOrBasicEnergyOfElement(elem) => {
                (self.supertype == Supertype::Creature && self.element == elem)
                    || (self.element == elem && self.energy_kind == Some(EnergyKind::Basic))
            }
            CardFilter::SpecialEnergy => {
                self.supertype == Supertype::Energy
                    && self.energy_kind == Some(EnergyKind::Special)
            }
            CardFilter::EnergyProviding(elem) => {
                self.supertype == Supertype::Energy
                    && match self.energy_provision {
                        EnergyProvision::AnyElement(_) => true,
                        EnergyProvision::Stage2AnyDual => elem == Element::Colorless,
                        EnergyProvision::BasicHostAnyElement
                        | EnergyProvision::ReturnAfterHostAttackDiscard
                        | EnergyProvision::ElementConditionShield(_)
                        | EnergyProvision::ElementFreeRetreat(_)
                        | EnergyProvision::ElementBenchDamageShield(_)
                        | EnergyProvision::ElementActiveDamageBonus { .. }
                        | EnergyProvision::TraitRestrictedDual { .. } => false,
                        EnergyProvision::Standard
                        | EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard => {
                            self.energy_provides == elem
                        }
                    }
            }
            CardFilter::AnyEnergy => self.supertype == Supertype::Energy,
        }
    }
}

/// Format parameters distinguishing Tier 0a Micro-TCG from full 60-card Standard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FormatConfig {
    pub ruleset: RulesetVersion,
    pub deck_size_per_seat: u8,
    pub opening_hand_size: u8,
    pub prizes_per_seat: u8,
    pub bench_limit: u8,
    /// `0` = unlimited turns (Standard); non-zero caps turn count (Tier 0a exact solving).
    pub turn_limit: u16,
    pub allow_turn1_supporter: bool,
    pub allow_turn1_attack: bool,
}

impl FormatConfig {
    pub const STANDARD_2026_02: Self = Self {
        ruleset: RulesetVersion::Standard2026_02,
        deck_size_per_seat: 60,
        opening_hand_size: 7,
        prizes_per_seat: 6,
        bench_limit: 5,
        turn_limit: 0,
        allow_turn1_supporter: false,
        allow_turn1_attack: false,
    };

    pub const TIER_0A_MICRO: Self = Self {
        ruleset: RulesetVersion::Standard2026_02,
        deck_size_per_seat: 12,
        opening_hand_size: 4,
        prizes_per_seat: 2,
        bench_limit: 1,
        turn_limit: 16,
        allow_turn1_supporter: false,
        allow_turn1_attack: false,
    };
}

/// Immutable card rules shared by every match bound to them: definitions,
/// compiled programs, predicates, and the attack-history index.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Registry {
    pub predicates: crate::predicates::Predicates,
    pub(crate) tracked_attacks: Vec<(CardDefId, u8)>,
    pub card_defs: Vec<CardDef>,
    /// Compiled flat bytecode programs referenced by `ProgramId`.
    pub(crate) programs: Vec<CompiledProgram>,
}

impl Registry {
    pub fn programs(&self) -> &[CompiledProgram] {
        &self.programs
    }
}

/// A `Registry` validated once and shared read-only by every `MatchSpec`
/// bound to it (`MatchSpec::bind`). Cloning shares the same allocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedRegistry(Arc<Registry>);

impl SharedRegistry {
    /// Validate the rules once, with the same checks and messages as `MatchSpec::with_predicates`.
    pub fn new(
        card_defs: Vec<CardDef>,
        programs: Vec<CompiledProgram>,
        predicates: crate::predicates::Predicates,
    ) -> Result<Self, &'static str> {
        validate_rules(&card_defs, &programs, &predicates)?;
        let tracked_attacks = tracked_attacks(&card_defs, &programs)?;
        Ok(Self(Arc::new(Registry {
            predicates,
            tracked_attacks,
            card_defs,
            programs,
        })))
    }

    /// `spec` reads exactly this registry's storage.
    pub fn backs(&self, spec: &MatchSpec) -> bool {
        Arc::ptr_eq(&self.0, &spec.registry)
    }
}

impl core::ops::Deref for SharedRegistry {
    type Target = Registry;

    #[inline]
    fn deref(&self) -> &Registry {
        &self.0
    }
}

/// Trajectory contract shared by the rules kernel, vector pools and search.
/// Distinct from the date of the official rules in `FormatConfig::ruleset`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum SimulationVersion {
    /// Original behavior for existing checkpoints and replays.
    #[default]
    Legacy = 1,
    /// Revised Trainer timing, public knowledge, attack attribution and Ability use.
    V2 = 2,
}

impl SimulationVersion {
    /// Select the rules before starting or reconstructing a match.
    #[must_use]
    pub fn configure(self, mut spec: MatchSpec) -> MatchSpec {
        spec.simulation_version = self;
        spec
    }
}

/// Immutable match specification shared across states, workers, and replays:
/// a shared `Registry` plus this match's physical deck binding.
///
/// Registry fields read through `Deref` (`spec.card_defs`, `spec.predicates`).
/// Writing through them (`DerefMut`) copies the registry first, so other specs
/// and the `SharedRegistry` never observe the edit; like any post-construction
/// edit it is not revalidated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchSpec {
    registry: Arc<Registry>,
    pub format: FormatConfig,
    /// Physical `CardId(0..card_count)` -> `CardDefId`.
    pub card_to_def: [CardDefId; MAX_CARDS],
    /// Total physical cards in this match (`2 * deck_size_per_seat`).
    pub card_count: u8,
    simulation_version: SimulationVersion,
}

impl core::ops::Deref for MatchSpec {
    type Target = Registry;

    #[inline]
    fn deref(&self) -> &Registry {
        &self.registry
    }
}

impl core::ops::DerefMut for MatchSpec {
    /// Copy-on-write: detaches this spec from any shared registry.
    fn deref_mut(&mut self) -> &mut Registry {
        Arc::make_mut(&mut self.registry)
    }
}

impl MatchSpec {
    /// Construct and validate an immutable `MatchSpec` with no external bytecode programs.
    pub fn new(
        format: FormatConfig,
        card_defs: Vec<CardDef>,
        p0_deck: &[CardDefId],
        p1_deck: &[CardDefId],
    ) -> Result<Self, &'static str> {
        Self::with_programs(format, card_defs, Vec::new(), p0_deck, p1_deck)
    }

    /// Construct and validate an immutable `MatchSpec` with compiled bytecode `programs`.
    pub fn with_programs(
        format: FormatConfig,
        card_defs: Vec<CardDef>,
        programs: Vec<CompiledProgram>,
        p0_deck: &[CardDefId],
        p1_deck: &[CardDefId],
    ) -> Result<Self, &'static str> {
        Self::with_predicates(
            format,
            card_defs,
            programs,
            crate::predicates::Predicates::default(),
            p0_deck,
            p1_deck,
        )
    }

    pub fn with_predicates(
        format: FormatConfig,
        card_defs: Vec<CardDef>,
        programs: Vec<CompiledProgram>,
        predicates: crate::predicates::Predicates,
        p0_deck: &[CardDefId],
        p1_deck: &[CardDefId],
    ) -> Result<Self, &'static str> {
        validate_format(format, p0_deck, p1_deck)?;
        validate_rules(&card_defs, &programs, &predicates)?;
        let card_to_def = bind_decks(format, &card_defs, p0_deck, p1_deck)?;
        let tracked_attacks = tracked_attacks(&card_defs, &programs)?;
        let registry = Registry {
            predicates,
            tracked_attacks,
            card_defs,
            programs,
        };
        Ok(Self::bound(Arc::new(registry), format, card_to_def))
    }

    /// Bind both ordered decks to an already validated `rules`. Same checks,
    /// messages, and precedence as `with_predicates` on the same rules; the
    /// registry is shared, not copied.
    pub fn bind(
        rules: &SharedRegistry,
        format: FormatConfig,
        p0_deck: &[CardDefId],
        p1_deck: &[CardDefId],
    ) -> Result<Self, &'static str> {
        validate_format(format, p0_deck, p1_deck)?;
        let card_to_def = bind_decks(format, &rules.card_defs, p0_deck, p1_deck)?;
        Ok(Self::bound(Arc::clone(&rules.0), format, card_to_def))
    }

    fn bound(
        registry: Arc<Registry>,
        format: FormatConfig,
        card_to_def: [CardDefId; MAX_CARDS],
    ) -> Self {
        Self {
            registry,
            format,
            card_to_def,
            card_count: (format.deck_size_per_seat as usize * 2) as u8,
            simulation_version: SimulationVersion::Legacy,
        }
    }

    /// Both specs read the same registry storage.
    pub fn same_registry(&self, other: &MatchSpec) -> bool {
        Arc::ptr_eq(&self.registry, &other.registry)
    }

    /// Original core opt-in for v2. Equivalent to `SimulationVersion::V2.configure(spec)`,
    /// including all v2 rule corrections.
    #[must_use]
    pub fn with_deferred_trainer_discard(self) -> Self {
        SimulationVersion::V2.configure(self)
    }

    #[inline]
    pub fn simulation_version(&self) -> SimulationVersion {
        self.simulation_version
    }

    /// Items and Supporters stay outside discard until their effects finish
    /// (Advanced Manual B-01, B-03).
    #[inline]
    pub fn defers_trainer_discard(&self) -> bool {
        self.simulation_version == SimulationVersion::V2
    }

    pub fn programs(&self) -> &[CompiledProgram] {
        &self.registry.programs
    }

    #[inline]
    pub fn program(&self, pid: ProgramId) -> &CompiledProgram {
        &self.registry.programs[pid.0 as usize]
    }

    #[inline]
    pub fn def_of(&self, card: CardId) -> &CardDef {
        let def_id = self.card_to_def[card.0 as usize];
        &self.registry.card_defs[def_id.0 as usize]
    }

    #[inline]
    pub fn def_id_of(&self, card: CardId) -> CardDefId {
        self.card_to_def[card.0 as usize]
    }

    #[inline]
    pub fn def(&self, def_id: CardDefId) -> &CardDef {
        &self.registry.card_defs[def_id.0 as usize]
    }
}

fn validate_format(
    format: FormatConfig,
    p0_deck: &[CardDefId],
    p1_deck: &[CardDefId],
) -> Result<(), &'static str> {
    let expected = format.deck_size_per_seat as usize;
    if expected == 0 || p0_deck.len() != expected || p1_deck.len() != expected {
        return Err("deck length does not match FormatConfig::deck_size_per_seat");
    }
    if expected * 2 > MAX_CARDS {
        return Err("combined deck size exceeds MAX_CARDS (120)");
    }
    if format.opening_hand_size == 0 {
        return Err("opening_hand_size must be >= 1");
    }
    if (format.opening_hand_size as usize) + (format.prizes_per_seat as usize) >= expected {
        return Err("opening_hand_size + prizes_per_seat must leave >= 1 card in deck");
    }
    if format.bench_limit > 8 {
        return Err("bench_limit exceeds MAX_BOARD_SLOTS per side (8)");
    }

    Ok(())
}

/// Registry checks that run before the decks are bound (programs, then definitions).
fn validate_rules(
    card_defs: &[CardDef],
    programs: &[CompiledProgram],
    predicates: &crate::predicates::Predicates,
) -> Result<(), &'static str> {
    for program in programs {
        predicates.program(program)?;
        validate_program(program)?;
    }

    // Validate every admitted CardDef upfront.
    for (idx, def) in card_defs.iter().enumerate() {
        predicates.definition(def)?;
        if def.id.0 as usize != idx {
            return Err("CardDef::id must equal its dense index in card_defs");
        }
        if def.supertype == Supertype::Creature && def.hp == 0 {
            return Err("Creature CardDef must have hp > 0");
        }
        if def.supertype == Supertype::Energy
            && matches!(def.energy_provision, EnergyProvision::AnyElement(0))
            || (def.supertype == Supertype::Energy
                && def.energy_provision == EnergyProvision::Standard
                && def.energy_amount == 0)
        {
            return Err("Energy CardDef must provide energy_amount > 0");
        }
        for ab in [def.ability, def.stadium_ability].into_iter().flatten() {
            if ab.unlimited_per_turn && ab.named_group_bit.is_some() {
                return Err("unlimited ability cannot also have a once-per-turn group");
            }
            if let Some(bit) = ab.named_group_bit
                && bit >= 32
            {
                return Err("AbilityDef::named_group_bit must be < 32");
            }
            if let Some(pid) = ab.program
                && (pid.0 as usize) >= programs.len()
            {
                return Err("AbilityDef references out-of-bounds ProgramId");
            }
            validate_simple_effect(ab.effect)?;
        }
        for passive in def.passives() {
            if let PassiveEffect::ActiveDamageBoostWhileCondition { cond, .. } = passive.effect
            {
                validate_condition(cond)?;
                if matches!(
                    cond,
                    Condition::HasZoneMatching {
                        zone: PickZone::Deck | PickZone::Hand,
                        ..
                    } | Condition::CanEvolutionSkip
                ) {
                    return Err("continuous damage modifiers require public information");
                }
            }
            if matches!(passive.effect, PassiveEffect::ExpandedBenchIfTeraInPlay { limit } if limit > 8)
            {
                return Err("expanded bench exceeds available slots");
            }
            if matches!(
                passive.effect,
                PassiveEffect::LockAbilitiesByFilter {
                    filter: BoardFilter::DamagedActiveWithMinEnergy(_)
                } | PassiveEffect::LockAbilitiesWhileActive {
                    filter: BoardFilter::DamagedActiveWithMinEnergy(_),
                    ..
                }
            ) {
                return Err("ability lock filter cannot depend on energy count");
            }

            if let Some(cond) = passive.when {
                validate_condition(cond)?;
                if matches!(
                    cond,
                    Condition::HasZoneMatching {
                        zone: PickZone::Deck | PickZone::Hand,
                        ..
                    } | Condition::CanEvolutionSkip
                        | Condition::LastCountPositive
                        | Condition::LastCountAtLeast(_)
                        | Condition::HostExtraEnergyAtLeast(_)
                ) {
                    return Err("passive gate requires an independent public condition");
                }
                if matches!(
                    passive.effect,
                    PassiveEffect::DisableAllToolsStadium
                        | PassiveEffect::MaxHpModifierStadium { .. }
                        | PassiveEffect::Stage2HpModifierStadium { .. }
                        | PassiveEffect::MaxHpBonus { .. }
                        | PassiveEffect::MaxHpBonusIfTrait { .. }
                        | PassiveEffect::MaxHpBonusIfElement { .. }
                ) && matches!(cond, Condition::HostRemainingHpAtMost(_))
                {
                    return Err("cyclic maximum HP gate");
                }
                if matches!(
                    passive.effect,
                    PassiveEffect::DisableAllToolsStadium
                        | PassiveEffect::LockAbilitiesByFilter { .. }
                        | PassiveEffect::LockAbilitiesWhileActive { .. }
                        | PassiveEffect::BasicEnergyProvidesDouble(_)
                ) && !matches!(
                    cond,
                    Condition::HostIsActive
                        | Condition::HostMovedToActiveThisTurn
                        | Condition::HostHasElement(_)
                        | Condition::HostHasSpecialCondition
                        | Condition::HostHasCondition(_)
                        | Condition::HostDamaged
                        | Condition::HostDamageCountersAtLeast(_)
                        | Condition::SupporterPlayedThisTurn { .. }
                        | Condition::HandSize { .. }
                        | Condition::HandSizesEqual
                        | Condition::HandNonEmpty(_)
                        | Condition::HandSizeBelow(_)
                        | Condition::FirstTurnOnly
                        | Condition::MorePrizesThanOpp
                        | Condition::OppPrizesEqual(_)
                        | Condition::OwnPrizesEqual(_)
                        | Condition::OppPrizesAtMost(_)
                        | Condition::StadiumInPlay
                        | Condition::OppKoLastTurn
                        | Condition::OppAttackDamageKoLastTurn
                        | Condition::OppActiveHasSpecialCondition
                        | Condition::OppActiveHasRuleBox
                        | Condition::DeckNonEmpty(_)
                ) {
                    return Err(
                        "gated ability locks and energy providers require independent source resolution",
                    );
                }
            }
            if matches!(
                passive.effect,
                PassiveEffect::CoinFlipSurviveKo { hp_left: 0 }
            ) {
                return Err("survival HP must be positive");
            }
        }
        if let Some(cond) = def.hand_bench_condition {
            if def.supertype != Supertype::Creature
                || !matches!(def.stage, Some(Stage::Stage1 | Stage::Stage2))
            {
                return Err("hand_bench_condition requires a Stage 1 or Stage 2 creature");
            }
            validate_condition(cond)?;
            if matches!(
                cond,
                Condition::HasZoneMatching {
                    zone: PickZone::Deck | PickZone::Hand,
                    ..
                } | Condition::CanEvolutionSkip
                    | Condition::LastCountPositive
                    | Condition::LastCountAtLeast(_)
            ) {
                return Err("hand_bench_condition must be a public predicate");
            }
        }
        if def.is_combined_stadium && def.trainer_kind != Some(TrainerKind::Stadium) {
            return Err("is_combined_stadium requires TrainerKind::Stadium");
        }
        for atk in def.attacks.iter().flatten() {
            if let Some(pid) = atk.program {
                let Some(prog) = programs.get(pid.0 as usize) else {
                    return Err("AttackDef references out-of-bounds ProgramId");
                };
                if prog
                    .preconditions
                    .iter()
                    .chain(&prog.any_preconditions)
                    .any(|c| {
                        matches!(
                            c,
                            Condition::HasZoneMatching {
                                zone: PickZone::Deck | PickZone::Hand,
                                ..
                            } | Condition::CanEvolutionSkip
                        )
                    })
                {
                    return Err("attack preconditions must be public predicates");
                }
            }
        }
        if let Some(pid) = def.trainer_program
            && (pid.0 as usize) >= programs.len()
        {
            return Err("CardDef::trainer_program references out-of-bounds ProgramId");
        }
        if let Some(trig) = def.trigger {
            if let Some(bit) = trig.named_group_bit
                && bit >= 32
            {
                return Err("TriggerDef::named_group_bit must be < 32");
            }
            if (trig.program.0 as usize) >= programs.len() {
                return Err("TriggerDef references out-of-bounds ProgramId");
            }
        }
        if let Some(eff) = def.trainer_effect {
            validate_simple_effect(eff)?;
        }
    }

    Ok(())
}

fn bind_decks(
    format: FormatConfig,
    card_defs: &[CardDef],
    p0_deck: &[CardDefId],
    p1_deck: &[CardDefId],
) -> Result<[CardDefId; MAX_CARDS], &'static str> {
    let expected = format.deck_size_per_seat as usize;
    let mut card_to_def = [CardDefId(0); MAX_CARDS];
    let mut p0_has_basic = false;
    let mut p1_has_basic = false;
    for (i, &def_id) in p0_deck.iter().enumerate() {
        let def = card_defs
            .get(def_id.0 as usize)
            .ok_or("p0 deck references unknown CardDefId")?;
        if def.is_basic_creature() && !def.enter_only_via_effect {
            p0_has_basic = true;
        }
        card_to_def[i] = def_id;
    }
    for (i, &def_id) in p1_deck.iter().enumerate() {
        let def = card_defs
            .get(def_id.0 as usize)
            .ok_or("p1 deck references unknown CardDefId")?;
        if def.is_basic_creature() && !def.enter_only_via_effect {
            p1_has_basic = true;
        }
        card_to_def[expected + i] = def_id;
    }
    if !p0_has_basic || !p1_has_basic {
        return Err("each deck must contain at least one Basic creature");
    }
    Ok(card_to_def)
}

/// Attack-history dependencies; checked after the decks are bound.
fn tracked_attacks(
    card_defs: &[CardDef],
    programs: &[CompiledProgram],
) -> Result<Vec<(CardDefId, u8)>, &'static str> {
    let mut tracked_attacks = Vec::new();
    let mut track = |cond| -> Result<(), &'static str> {
        if let Condition::AttackUsedLastOwnTurn { def, slot }
        | Condition::AttackUnusedLastOwnTurn { def, slot } = cond
        {
            if usize::from(slot) >= 2
                || card_defs
                    .get(usize::from(def.0))
                    .and_then(|d| d.attacks[usize::from(slot)])
                    .is_none()
            {
                return Err("unknown attack history reference");
            }
            tracked_attacks.push((def, slot));
        }
        Ok(())
    };
    for p in programs {
        for &c in p.preconditions.iter().chain(&p.any_preconditions) {
            track(c)?;
        }
        for &ins in &p.instrs {
            match ins {
                Instr::JumpIf { cond, .. } => track(cond)?,
                Instr::ChooseMode { mode_conds, .. } => {
                    for c in mode_conds.into_iter().flatten() {
                        track(c)?;
                    }
                }
                _ => {}
            }
        }
    }
    for d in card_defs {
        if let Some(c) = d.hand_bench_condition {
            track(c)?;
        }
        for p in d.passives() {
            if let Some(c) = p.when {
                track(c)?;
            }
            if let PassiveEffect::ActiveDamageBoostWhileCondition { cond, .. } = p.effect {
                track(cond)?;
            }
        }
    }
    tracked_attacks.sort_unstable();
    tracked_attacks.dedup();
    Ok(tracked_attacks)
}

fn validate_condition(cond: Condition) -> Result<(), &'static str> {
    if matches!(
        cond,
        Condition::HasZoneMatching {
            seat: RelSeat::Opponent,
            zone: PickZone::Hand | PickZone::Deck,
            ..
        }
    ) {
        return Err("condition inspects opponent hidden cards");
    }
    Ok(())
}

fn validate_program(prog: &CompiledProgram) -> Result<(), &'static str> {
    let len = prog.instrs.len();
    if prog.instrs.last() != Some(&Instr::Halt) {
        return Err("program must end in Halt");
    }
    if usize::from(prog.max_fuel) < len {
        return Err("program has insufficient fuel");
    }
    for &cond in prog.preconditions.iter().chain(&prog.any_preconditions) {
        validate_condition(cond)?;
    }
    let filtered_any_hand_preconds = prog
        .any_preconditions
        .iter()
        .any(|&c| {
            matches!(
                c,
                Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Hand,
                    filter,
                    min,
                } if min > 0 && filter != CardFilter::Any
            )
        });
    if filtered_any_hand_preconds {
        return Err("filtered Actor Hand HasZoneMatching precondition is not allowed in any_preconditions");
    }
    let filtered_hand_preconds = prog
        .preconditions
        .iter()
        .filter(|&&c| {
            matches!(
                c,
                Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Hand,
                    filter,
                    min,
                } if min > 0 && filter != CardFilter::Any
            )
        })
        .count();
    if filtered_hand_preconds > 1 {
        return Err("program cannot contain multiple filtered Actor Hand HasZoneMatching preconditions");
    }

    // Union of reveal states reaching each PC. Forward edges make a single pass exact.
    const CLOSED: u8 = 1;
    const OPEN: u8 = 2;
    let mut incoming = vec![0; len];
    incoming[0] = CLOSED;
    let mut mask = 0;
    for (pc, &instr) in prog.instrs.iter().enumerate() {
        mask |= 1 << instr.opcode_id();
        let mut states = incoming[pc];
        match instr {
            Instr::Halt => {
                if states & OPEN != 0 {
                    return Err("opponent hand still revealed at Halt");
                }
                continue;
            }
            Instr::RevealOppHand { active } => {
                let (before, after) = if active {
                    (CLOSED, OPEN)
                } else {
                    (OPEN, CLOSED)
                };
                if states & after != 0 {
                    return Err("unbalanced opponent hand reveal");
                }
                if states == before {
                    states = after;
                }
            }
            Instr::AddSeatLock { kind, .. }
                if !matches!(
                    kind,
                    crate::EffectKind::None
                        | crate::EffectKind::ItemLock
                        | crate::EffectKind::AceSpecLock
                        | crate::EffectKind::ExtraPrizeOnActiveKoIfTera
                        | crate::EffectKind::EvolveFromHandLock
                        | crate::EffectKind::PoisonedCantRetreat
                ) =>
            {
                return Err("invalid seat lock");
            }
            Instr::ChooseMode {
                count,
                jump_targets,
                mode_conds,
            } => {
                if !(2..=3).contains(&count) {
                    return Err("mode count must be two or three");
                }
                if mode_conds[count as usize..].iter().any(Option::is_some) {
                    return Err("unused mode condition must be None");
                }
                for (i, &target) in jump_targets[..count as usize].iter().enumerate() {
                    if let Some(cond) = mode_conds[i] {
                        validate_condition(cond)?;
                        if matches!(
                            cond,
                            Condition::HasZoneMatching {
                                zone: PickZone::Deck | PickZone::Hand,
                                ..
                            } | Condition::CanEvolutionSkip
                        ) {
                            return Err("mode condition must be a public predicate");
                        }
                    }
                    let target = usize::from(target);
                    if target <= pc || target >= len {
                        return Err("invalid mode target");
                    }
                    incoming[target] |= states;
                }
                if mode_conds[..count as usize].iter().all(Option::is_some) && pc + 1 < len {
                    incoming[pc + 1] |= states;
                }
                continue;
            }
            Instr::TopDeckPick {
                look,
                min,
                max,
                filter,
                dest,
                reveal_public,
                ..
            } => {
                if max == 0 || min > max || max > look {
                    return Err("invalid top deck bounds");
                }
                match dest {
                    PickDest::ActorHand => {
                        if !reveal_public && filter != CardFilter::Any {
                            return Err("private filtered top-deck pick into hand must reveal publicly");
                        }
                    }
                    PickDest::AttachToHost | PickDest::AttachToChosenActorSlots => {
                        if !matches!(
                            filter,
                            CardFilter::Pred(_) | CardFilter::AnyEnergy
                                | CardFilter::BasicEnergy
                                | CardFilter::BasicEnergyOfElement(_)
                                | CardFilter::BasicEnergyOfEitherElement(..)
                                | CardFilter::SpecialEnergy
                                | CardFilter::EnergyProviding(_)
                        ) {
                            return Err("top deck attach destination requires an energy filter");
                        }
                    }
                    _ => return Err("unsupported top deck pick destination"),
                }
            }
            Instr::BottomDeckPick {
                look,
                min,
                max,
                filter,
                reveal_public,
                ..
            } => {
                if max == 0 || min > max || max > look {
                    return Err("invalid top deck bounds");
                }
                if !reveal_public && filter != CardFilter::Any {
                    return Err("private filtered bottom-deck pick into hand must reveal publicly");
                }
            }
            Instr::DealScaledDamage {
                scale: DamageScale::ZoneCount(RelSeat::Opponent, PickZone::Deck | PickZone::Hand, _),
                ..
            }
            | Instr::DrawUntilScaledHandSize {scale: DamageScale::ZoneCount(RelSeat::Opponent, PickZone::Deck | PickZone::Hand, _), ..}
            | Instr::TargetedHits(crate::bytecode::TargetedHits {scale: DamageScale::ZoneCount(RelSeat::Opponent, PickZone::Deck | PickZone::Hand, _), ..})
            | Instr::DealScaledDamageOpts {
                scale: DamageScale::ZoneCount(RelSeat::Opponent, PickZone::Deck | PickZone::Hand, _),
                ..
            } => return Err("scale reads opponent hidden cards"),
            Instr::Jump { target_pc }
            | Instr::JumpIf { target_pc, .. }
            | Instr::FlipCoinJump {
                on_tails_pc: target_pc,
            } => {
                let target = usize::from(target_pc);
                if target <= pc || target >= len {
                    return Err("jump must be strictly forward and in bounds");
                }
                incoming[target] |= states;
                if let Instr::JumpIf { cond, .. } = instr {
                    validate_condition(cond)?;
                } else if matches!(instr, Instr::Jump { .. }) {
                    continue;
                }
            }
            Instr::PickFromZone {
                zone_owner,
                src,
                filter,
                min,
                max,
                distinct_elements,
                dest,
                reveal_public,
            } => {
                if max == 0 || min > max {
                    return Err("invalid pick bounds");
                }
                if dest.is_hand_reveal() && (zone_owner != RelSeat::Actor || src != PickZone::Hand)
                    || matches!(dest, PickDest::AttachAllToOneChosenSlot(_)) && (zone_owner != RelSeat::Actor || src != PickZone::Deck)
                { return Err("invalid source for joint selection"); }
                if dest.is_hand_reveal() && min > 0 && filter != CardFilter::Any {
                    if pc != 0 || (distinct_elements && min > 1) {
                        return Err("mandatory filtered hand reveal must run at pc 0 without distinct-element multi-picks");
                    }
                    let guarded = prog.preconditions.iter().any(|&c| {
                        matches!(
                            c,
                            Condition::HasZoneMatching {
                                seat: RelSeat::Actor,
                                zone: PickZone::Hand,
                                filter: pf,
                                min: pm,
                            } if pf == filter && pm >= min
                        )
                    });
                    if !guarded {
                        return Err("mandatory filtered hand reveal requires a matching HasZoneMatching precondition");
                    }
                    let mandatory_reveals = prog.instrs.iter().filter(|&&i| {
                        matches!(
                            i,
                            Instr::PickFromZone {
                                dest: PickDest::RevealInHand | PickDest::RevealInHandCountElements,
                                min: m,
                                filter: f,
                                ..
                            } if m > 0 && f != CardFilter::Any
                        )
                    }).count();
                    if mandatory_reveals > 1 {
                        return Err("program cannot contain multiple mandatory filtered hand reveals");
                    }
                }
                if dest == PickDest::ActorTopDeckOrdered
                    && !reveal_public
                    && (filter != CardFilter::Any || distinct_elements || src == PickZone::Discard)
                {
                    // Privately held cards are resampled freely by the opponent, so a hidden
                    // ordered pick must not carry public selection constraints.
                    return Err("private top-of-deck pick must be unconstrained");
                }
                if src == PickZone::Deck
                    && dest == PickDest::ActorHand
                    && !reveal_public
                    && (filter != CardFilter::Any || distinct_elements)
                {
                    return Err("private filtered deck search into hand must reveal publicly");
                }
                if zone_owner == RelSeat::Opponent
                    && (src == PickZone::Deck || (src == PickZone::Hand && states != OPEN))
                {
                    return Err("pick inspects opponent hidden cards");
                }
                if dest == PickDest::SwapSelectedSlotRoot
                    && (src != PickZone::Discard
                        || zone_owner != RelSeat::Actor
                        || max > 1
                        || !matches!(
                            filter,
                            CardFilter::Pred(_)
                                | CardFilter::BasicCreature { .. }
                                | CardFilter::BasicCreatureOfElement { .. }
                        ))
                {
                    return Err("root swap takes at most one own discarded Basic creature");
                }
                if dest == PickDest::ZoneOwnerDeckBottom
                    && (src != PickZone::Hand
                        || (zone_owner == RelSeat::Actor
                            && !reveal_public
                            && (filter != CardFilter::Any || distinct_elements)))
                {
                    return Err("bottom placement requires a revealed or unconstrained hand card");
                }
                if src == PickZone::Deck && dest == PickDest::ZoneOwnerDiscard {
                    return Err("cannot pick deck cards for zone-owner discard");
                }
                if dest == PickDest::ActorTopDeckOrdered && zone_owner != RelSeat::Actor {
                    return Err("top-of-deck destination requires actor-owned source");
                }
                match dest {
                    PickDest::ActorBenchAnyStage if !matches!(filter, CardFilter::Pred(_) | CardFilter::AnyCreature | CardFilter::StageCreature { .. }
                        | CardFilter::EvolutionCreature | CardFilter::HasSpecies(_) | CardFilter::SameSpeciesAsSource) => {
                        return Err("any-stage bench destination requires a creature filter");
                    }
                    PickDest::ActorBench | PickDest::ZoneOwnerBench
                        if !matches!(
                            filter,
                            CardFilter::Pred(_) | CardFilter::BasicCreature { .. }
                                | CardFilter::BasicCreatureOfElement { .. }
                                | CardFilter::BasicCreatureWithTrait(_)
                                | CardFilter::BasicCreatureMaxHpOfElement { .. }
                                | CardFilter::StageCreature {
                                    stage: Stage::Basic
                                }
                                | CardFilter::SameSpeciesAsSource
                        ) =>
                    {
                        return Err("bench destination requires a basic creature filter");
                    }
                    PickDest::AttachAllToOneChosenSlot(_) | PickDest::AttachToMatchingActorSlots(_)
                    | PickDest::AttachToChosenActorSlots
                    | PickDest::AttachToSelectedSlot
                    | PickDest::AttachToHost
                    | PickDest::SplitHandAndAttach
                        if !matches!(
                            filter,
                            CardFilter::Pred(_) | CardFilter::AnyEnergy
                                | CardFilter::BasicEnergy
                                | CardFilter::BasicEnergyOfElement(_)
                                | CardFilter::BasicEnergyOfEitherElement(..)
                        ) =>
                    {
                        return Err("attachment destination requires an energy filter");
                    }
                    _ => {}
                }
            }
            Instr::GuessHiddenStat => {
                if pc != 0 {
                    return Err("GuessHiddenStat must run at pc 0");
                }
                let guarded = prog.preconditions.iter().any(|&c| {
                    matches!(
                        c,
                        Condition::HasZoneMatching {
                            seat: RelSeat::Actor,
                            zone: PickZone::Hand,
                            filter: CardFilter::AnyCreature,
                            min,
                        } if min >= 1
                    )
                });
                if !guarded {
                    return Err("GuessHiddenStat requires HasZoneMatching(Actor, Hand, AnyCreature, >=1) precondition");
                }
                if prog.instrs.iter().filter(|i| matches!(i, Instr::GuessHiddenStat)).count() > 1 {
                    return Err("program cannot contain multiple GuessHiddenStat instructions");
                }
            }
            Instr::DiscardTools { min, max, .. } if min > max => {
                return Err("invalid pick bounds");
            }
            Instr::CopyLastDiscardedAttack { .. } | Instr::CopyOppAttack { .. } | Instr::CopyBenchAttack { .. } | Instr::CopyOppActiveAttackIfTera if (states & OPEN) != 0 => {
                return Err("CopyBenchAttack cannot run while opponent hand reveal is open");
            }
            Instr::DiscardOwnBoardEnergyFiltered { filter, min, max, .. } => {
                if max == 0 || min > max {
                    return Err("invalid board energy discard bounds");
                }
                if !matches!(
                    filter,
                    CardFilter::Pred(_)
                        | CardFilter::AnyEnergy
                        | CardFilter::BasicEnergy
                        | CardFilter::BasicEnergyOfElement(_)
                        | CardFilter::BasicEnergyOfEitherElement(..)
                        | CardFilter::SpecialEnergy
                        | CardFilter::EnergyProviding(_)
                ) {
                    return Err("board energy discard requires an energy filter");
                }
            }
            Instr::MoveHostEnergy {
                min,
                max,
                filter,
                to_hand,
                to_deck,
            } => {
                if max == 0 || min > max || (to_hand && to_deck) {
                    return Err("invalid host energy move bounds or destination");
                }
                if !matches!(
                    filter,
                    CardFilter::Pred(_) | CardFilter::AnyEnergy
                        | CardFilter::BasicEnergy
                        | CardFilter::BasicEnergyOfElement(_)
                        | CardFilter::BasicEnergyOfEitherElement(..)
                        | CardFilter::SpecialEnergy
                        | CardFilter::EnergyProviding(_)
                ) {
                    return Err("host energy move requires an energy filter");
                }
            }
            Instr::SearchAttachToChosenBoard { active_condition, .. }
                if !crate::state::valid_condition_mask(active_condition) => {
                return Err("invalid attachment condition mask");
            }
            Instr::SearchAttachToChosenBoard { max_hosts, .. } if !(1..=9).contains(&max_hosts) => {
                return Err("invalid search attachment bounds");
            }
            Instr::AttachToDistinctTargets {
                card_filter,
                min_targets,
                max_targets,
                ..
            } => {
                if max_targets == 0 || min_targets > max_targets {
                    return Err("invalid distinct attach target bounds");
                }
                if !matches!(
                    card_filter,
                    CardFilter::Pred(_) | CardFilter::AnyEnergy
                        | CardFilter::BasicEnergy
                        | CardFilter::BasicEnergyOfElement(_)
                        | CardFilter::BasicEnergyOfEitherElement(..)
                        | CardFilter::SpecialEnergy
                        | CardFilter::EnergyProviding(_)
                ) {
                    return Err("distinct attach requires an energy filter");
                }
            }
            Instr::BenchSnipeFiltered { max_targets: 0, .. }
            | Instr::BenchSnipeFiltered { damage: 0, .. }
            | Instr::TargetedHits(crate::bytecode::TargetedHits { picks: 0, all_matching: false, .. })
            | Instr::AllocateOppDamage { picks: 0, .. }
            | Instr::AllocateOppDamage { damage_per_pick: 0, .. } => {
                return Err("targeted damage requires positive damage and picks");
            }
            Instr::MultiplyOppCounters {
                min_targets,
                max_targets,
                multiplier,
            } if min_targets > max_targets || max_targets == 0 || multiplier < 2 => {
                return Err("invalid counter multiplier");
            }
            Instr::DrawPerLastCount { per_card: 0 }
            | Instr::HealActivePerLastCount { per_card: 0 }
            | Instr::PlaceCountersOnChosenOppSlot { counters: 0 }
            | Instr::PlaceCountersOnSeatActive { counters: 0, .. }
            | Instr::Draw { count: 0, .. }
            | Instr::DrawUntilHandSize { count: 0 }
            | Instr::TopDeckSplit { look: 0 }
            | Instr::MoveDamageCounters { max_counters: 0 }
            | Instr::PlaceCountersOnSelectedSlot { counters: 0 }
            | Instr::DistributeBenchCounters { counters: 0 }
            | Instr::PlaceActiveCountersPerHand {
                counters_per_card: 0,
            }
            | Instr::HealActive { amount: 0 }
            | Instr::HealBoard { amount: 0, .. }
            | Instr::HealBoardFiltered { amount: 0, .. }
            | Instr::DiscardHostEnergyByUnits { min_units: 0, .. }
            | Instr::HitWithEnergyDiscard { units: 0, .. }
            | Instr::HitWithEnergyDiscard { damage: 0, .. }
            | Instr::MoveHostEnergyUnitsToChosenBench { units: 0 }
            | Instr::PlaceCountersOnEachOppSlot { counters: 0 }
            | Instr::SelfAttackDamage { damage: 0 }
            | Instr::DiscardTools { max: 0, .. }
            | Instr::DiscardOwnBoardEnergy { max: 0, .. }
            | Instr::MoveOppDamageCounters { max_counters: 0 }
            | Instr::DiscardTopDeck { count: 0, .. }
            | Instr::DiscardTopAndRecover { count: 0 }
            | Instr::DiscardTopDeckCountMatching { count: 0, .. }
            | Instr::MoveEnergyBetween { max: 0, .. }
            | Instr::BounceSlots { count: 0, .. }
            | Instr::DiscardHandExactly { count: 0, .. }
            | Instr::DiscardRandomHand { count: 0, .. } => {
                return Err("instruction count must be positive");
            }
            _ => {}
        }
        incoming[pc + 1] |= states;
    }
    if mask != prog.op_mask {
        return Err("program opcode mask mismatch");
    }
    Ok(())
}

fn validate_simple_effect(eff: SimpleEffect) -> Result<(), &'static str> {
    match eff {
        SimpleEffect::SearchDeckToHand {
            min_count,
            max_count,
            ..
        }
        | SimpleEffect::SearchDeckToBench {
            min_count,
            max_count,
            ..
        } => {
            if max_count == 0 || min_count > max_count {
                return Err("search effect requires 0 <= min_count <= max_count and max_count > 0");
            }
            Ok(())
        }
        SimpleEffect::TopDeckSplit { look } => {
            if look == 0 {
                return Err("TopDeckSplit requires look >= 1");
            }
            Ok(())
        }
        _ => Ok(()),
    }
}
