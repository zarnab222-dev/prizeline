//! Authoring helpers used by more than one set module: registry entry constructors for
//! `define_set!` declarations, `CardDraft` starting points, and shared effect pieces.

use crate::author::{AbilityDraft, AttackDraft, CardDraft, attack, prog};
use crate::traits::{TRAIT_MEGA, TRAIT_TERA};
use crate::{CardProvenance, CardVerificationStatus, StandardCardEntry, card_ref, verified};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{SlotAction, SlotTarget};
use prizeline_core::predicates::{Predicates, SlotPred};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, CardFilter, CompiledProgram, Condition, Element, EnergyCost, PassiveEffect,
    PickZone,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, EnergyKind,
    ProgramBuilder, RulingRef, TrainerKind, VerifyError,
};

// ---------------------------------------------------------------------------------------------
// Registry entries
// ---------------------------------------------------------------------------------------------

const fn entry(name: &'static str, supertype: CardSupertype) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name: name,
        canonical_set: "",
        canonical_number: "",
        supertype,
        stage: None,
        trainer_kind: None,
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[],
        provenance: verified("", ""),
    }
}

const fn creature_entry(
    name: &'static str,
    stage: CreatureStage,
    element: ElementType,
    hp: u16,
) -> StandardCardEntry {
    StandardCardEntry {
        stage: Some(stage),
        element: Some(element),
        hp,
        ..entry(name, CardSupertype::Creature)
    }
}

pub(super) const fn basic(name: &'static str, element: ElementType, hp: u16) -> StandardCardEntry {
    creature_entry(name, CreatureStage::Basic, element, hp)
}

pub(super) const fn stage1(name: &'static str, element: ElementType, hp: u16) -> StandardCardEntry {
    creature_entry(name, CreatureStage::Stage1, element, hp)
}

pub(super) const fn stage2(name: &'static str, element: ElementType, hp: u16) -> StandardCardEntry {
    creature_entry(name, CreatureStage::Stage2, element, hp)
}

const fn trainer_entry(name: &'static str, kind: TrainerKind) -> StandardCardEntry {
    StandardCardEntry {
        trainer_kind: Some(kind),
        ..entry(name, CardSupertype::Trainer)
    }
}

pub(super) const fn item(name: &'static str) -> StandardCardEntry {
    trainer_entry(name, TrainerKind::Item)
}

pub(super) const fn supporter(name: &'static str) -> StandardCardEntry {
    trainer_entry(name, TrainerKind::Supporter)
}

pub(super) const fn stadium(name: &'static str) -> StandardCardEntry {
    trainer_entry(name, TrainerKind::Stadium)
}

pub(super) const fn tool(name: &'static str) -> StandardCardEntry {
    trainer_entry(name, TrainerKind::Tool)
}

pub(super) const fn basic_energy(name: &'static str, element: ElementType) -> StandardCardEntry {
    StandardCardEntry {
        energy_kind: Some(EnergyKind::Basic),
        element: Some(element),
        ..entry(name, CardSupertype::Energy)
    }
}

pub(super) const fn special_energy(name: &'static str) -> StandardCardEntry {
    StandardCardEntry {
        energy_kind: Some(EnergyKind::Special),
        ..entry(name, CardSupertype::Energy)
    }
}

impl StandardCardEntry {
    /// Pokémon ex: Rule Box, two Prizes.
    pub(super) const fn ex(self) -> Self {
        Self {
            prize_value: 2,
            has_rule_box: true,
            ..self
        }
    }

    /// Mega Evolution Pokémon ex: Rule Box, three Prizes, Mega trait.
    pub(super) const fn mega_ex(self) -> Self {
        Self {
            prize_value: 3,
            has_rule_box: true,
            ..self.traits(TRAIT_MEGA)
        }
    }

    pub(super) const fn tera(self) -> Self {
        Self {
            is_tera: true,
            ..self.traits(TRAIT_TERA)
        }
    }

    pub(super) const fn traits(self, mask: u32) -> Self {
        Self {
            trait_mask: self.trait_mask | mask,
            ..self
        }
    }

    pub(super) const fn ace_spec(self) -> Self {
        Self {
            is_ace_spec: true,
            ..self
        }
    }

    /// Element of a typed Special Energy.
    pub(super) const fn typed(self, element: ElementType) -> Self {
        Self {
            element: Some(element),
            ..self
        }
    }

    pub(super) const fn cats(self, categories: &'static [EffectCategory]) -> Self {
        Self { categories, ..self }
    }

    /// Verified provenance citing the printing's Limitless card page.
    pub(super) const fn verified(self, note: &'static str) -> Self {
        self.verified_src("", note)
    }

    pub(super) const fn verified_src(self, source: &'static str, note: &'static str) -> Self {
        Self {
            provenance: verified(source, note),
            ..self
        }
    }

    /// Draft provenance citing the printing's Limitless id and the 2026-02 rulebook.
    pub(super) const fn draft(self, note: &'static str) -> Self {
        self.draft_src("", note)
    }

    pub(super) const fn draft_src(self, source: &'static str, note: &'static str) -> Self {
        Self {
            provenance: card_ref(source, note),
            ..self
        }
    }

    /// Pins the canonical printing (`define_set!` passes the default provenance sources).
    pub(super) const fn printing(
        self,
        set: &'static str,
        number: &'static str,
        verified_source: &'static str,
        draft_source: &'static str,
    ) -> Self {
        let CardProvenance {
            status,
            ruling: RulingRef { source, note },
        } = self.provenance;
        let source = match (source.is_empty(), status) {
            (false, _) => source,
            (true, CardVerificationStatus::Verified) => verified_source,
            (true, CardVerificationStatus::Draft) => draft_source,
        };
        Self {
            canonical_set: set,
            canonical_number: number,
            provenance: CardProvenance {
                status,
                ruling: RulingRef { source, note },
            },
            ..self
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Card drafts
// ---------------------------------------------------------------------------------------------

/// Creature with a Weakness; chain `.resist`, `.evolves`, `.ability`, `.attacks`, ...
pub(super) fn creature(weakness: Element, retreat: u8) -> CardDraft {
    CardDraft {
        weakness: Some(weakness),
        ..no_weakness(retreat)
    }
}

pub(super) fn no_weakness(retreat: u8) -> CardDraft {
    CardDraft {
        retreat,
        ..CardDraft::default()
    }
}

pub(super) fn trainer(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        trainer: Some(prog(f)?),
        ..CardDraft::default()
    })
}

pub(super) fn stadium_draft(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        stadium_ability: Some(AbilityDraft {
            named_group_bit: None,
            unlimited_per_turn: false,
            requires_opp_ko_last_turn: false,
            program: prog(f)?,
        }),
        ..CardDraft::default()
    })
}

pub(super) fn energy(provision: EnergyProvision) -> CardDraft {
    CardDraft {
        energy_provision: provision,
        ..CardDraft::default()
    }
}

pub(super) fn passive(passive: PassiveEffect) -> CardDraft {
    CardDraft {
        passive,
        ..CardDraft::default()
    }
}

/// Draft whose trainer program needs catalog predicates interned at pool compile time.
pub(super) fn predicate_draft(
    compile: fn(CardDraft, &mut Predicates) -> Result<CardDraft, BuildError>,
) -> CardDraft {
    CardDraft {
        with_predicates: Some(compile),
        ..CardDraft::default()
    }
}

pub(super) fn predicated_trainer(
    draft: CardDraft,
    preds: &Predicates,
    f: impl FnOnce(&mut ProgramBuilder),
) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        trainer: Some(checked(preds, f)?),
        ..draft
    })
}

pub(super) fn checked(
    preds: &Predicates,
    f: impl FnOnce(&mut ProgramBuilder),
) -> Result<CompiledProgram, BuildError> {
    let mut b = ProgramBuilder::new();
    f(&mut b);
    b.build_with_predicates(preds)
}

// ---------------------------------------------------------------------------------------------
// Shared effect pieces
// ---------------------------------------------------------------------------------------------

/// Opposing Active ex (or V; none is registered). Pinned by `rule_box_means_ex_and_no_v_is_registered`.
pub(super) const ACTIVE_EX: BoardFilter = BoardFilter::ActiveAndRuleBox;

/// Bound for "any amount" / "whole hand": exceeds every zone (`MAX_CARDS` is 120).
pub(super) const ANY_AMOUNT: u8 = u8::MAX;

pub(super) const BASIC: CardFilter = CardFilter::BasicCreature { max_hp: None };

pub(super) const BASIC_LIGHTNING: CardFilter = CardFilter::BasicEnergyOfElement(Element::Lightning);

/// Lasting effects (and host locks) expire at the start of turn `now + turns_ahead`: this one
/// ends after the next opposing turn.
pub(super) const DURING_OPP_NEXT_TURN: u8 = 2;

/// Every Rule Box creature in this pool is an ex, and conversely.
/// Enforced by `every_rule_box_creature_in_the_pool_is_an_ex_and_none_is_a_v`.
pub(super) const EX: BoardFilter = BoardFilter::RuleBox;

pub(super) fn ex_bonus_attack(
    cost: EnergyCost,
    base: u16,
    bonus: u16,
) -> Result<AttackDraft, BuildError> {
    attack(cost, base, |b| {
        b.if_else(
            Condition::ActiveMatches { seat: Opponent, filter: EX },
            |b| {
                b.deal_active_damage(base + bonus);
            },
            |b| {
                b.deal_active_damage(base);
            },
        );
    })
}

/// A fixed hit with a mandatory discard. The Energy choices precede any
/// damage-prevention flip, but the cards stay attached through damage (Compendium 2002).
pub(super) fn energy_discard_attack(
    cost: EnergyCost,
    damage: u16,
    units: u8,
    element: Option<Element>,
) -> Result<AttackDraft, BuildError> {
    attack(cost, damage, |b| {
        b.hit_with_energy_discard(damage, units, element, false);
    })
}

/// "During your next turn": expires at the start of the actor's turn after next.
pub(super) const UNTIL_END_OF_NEXT_OWN_TURN: u8 = 3;

pub(super) const fn cost_f(n: u8) -> EnergyCost {
    EnergyCost::single(Element::Fighting, n, 0)
}

pub(super) fn discarded(filter: CardFilter, min: u8) -> Condition {
    Condition::HasZoneMatching {
        seat: Actor,
        zone: PickZone::Discard,
        filter,
        min,
    }
}

pub(super) const fn opp_has(filter: BoardFilter) -> Condition {
    Condition::HasBoardMatching {
        seat: Opponent,
        filter,
    }
}

/// Species id `compile_standard_card_pool` assigns to `name`: its first registry index + 1.
///
/// # Panics
///
/// When no registered printing is named `name`.
pub(super) fn registry_species(name: &str) -> u16 {
    let id = crate::worlds_2026::card_def_id(name)
        .unwrap_or_else(|| panic!("species {name:?} is not registered"));
    id.0 + 1
}

pub(super) fn slot_pred(preds: &mut Predicates, pred: SlotPred) -> Result<BoardFilter, BuildError> {
    preds
        .slot(pred)
        .map_err(|e| BuildError::Verify(VerifyError::InvalidPredicate(e)))
}

/// Flip one coin and deal `heads` damage on heads or `tails` damage on tails (skipping 0-damage hits).
pub(super) fn flip_damage(b: &mut ProgramBuilder, heads: u16, tails: u16) {
    b.coin_flip(
        |b| {
            if heads > 0 {
                b.deal_active_damage(heads);
            }
        },
        |b| {
            if tails > 0 {
                b.deal_active_damage(tails);
            }
        },
    );
}

/// Flip `coins` coins (always flipping every coin) and deal `per_head * heads` as a single hit
/// (skipping the hit on zero heads).
pub(super) fn damage_per_heads(b: &mut ProgramBuilder, coins: u8, per_head: u16) {
    fn step(b: &mut ProgramBuilder, left: u8, heads: u16, per_head: u16) {
        if left == 0 {
            if heads > 0 {
                b.deal_active_damage(heads * per_head);
            }
            return;
        }
        b.coin_flip(
            |b| step(b, left - 1, heads + 1, per_head),
            |b| step(b, left - 1, heads, per_head),
        );
    }
    step(b, coins, 0, per_head);
}

/// Flip `coins` coins (always flipping every coin) and deal `all_heads` if every flip is heads,
/// or `otherwise` on any tails (skipping 0-damage hits).
pub(super) fn all_heads_damage(b: &mut ProgramBuilder, coins: u8, all_heads: u16, otherwise: u16) {
    fn step(b: &mut ProgramBuilder, left: u8, ok: bool, all_heads: u16, otherwise: u16) {
        if left == 0 {
            let dmg = if ok { all_heads } else { otherwise };
            if dmg > 0 {
                b.deal_active_damage(dmg);
            }
            return;
        }
        b.coin_flip(
            |b| step(b, left - 1, ok, all_heads, otherwise),
            |b| step(b, left - 1, false, all_heads, otherwise),
        );
    }
    step(b, coins, true, all_heads, otherwise);
}

/// Discard one Energy card (or Special Energy only) specifically from the opponent's Active slot.
pub(super) fn discard_opp_active_energy(b: &mut ProgramBuilder, special_only: bool) {
    b.slot_op(
        SlotTarget::OppActive,
        SlotAction::DiscardEnergy { special_only },
    );
}
