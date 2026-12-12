//! Opaque external vocabulary: `CardDefId -> ext_id` fallback, per-printing attack
//! ids, and per-definition observation metadata. All values are caller-supplied
//! integers; this crate never embeds an external card table.

use prizeline_core::{CardDef, CardDefId, Element, Supertype, spec::EnergyProvision};

use crate::EnvError;

/// Per-definition observation metadata (numeric codes only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CardObsMeta {
    pub supertype: u8,
    /// `0` basic, `1` stage 1, `2` stage 2, `255` not a creature.
    pub stage: u8,
    pub element: u8,
    pub max_hp: u16,
    pub base_retreat: u8,
    pub prize_value: u8,
    pub rule_box: bool,
    pub tera: bool,
    pub ace_spec: bool,
    /// Energy provision bitmask: bit `e` set when the card can provide
    /// `Element` ordinal `e` (16-bit, never truncated).
    pub energy_provides: u16,
    pub energy_amount: u8,
    /// `0..=3` item/supporter/stadium/tool, `255` not a trainer.
    pub trainer_kind: u8,
}

impl CardObsMeta {
    pub fn from_def(def: &CardDef) -> Self {
        let (energy_provides, energy_amount) = if def.supertype != Supertype::Energy {
            (0, 0)
        } else {
            let any = (1 << Element::COUNT) - 1;
            match def.energy_provision {
                EnergyProvision::Standard => (1 << def.energy_provides as u8, def.energy_amount),
                EnergyProvision::AnyElement(n) => (any, n),
                EnergyProvision::BasicHostAnyElement => (any, 1),
                EnergyProvision::Stage2AnyDual => (any, 2),
                EnergyProvision::TraitRestrictedDual { elem_a, elem_b, .. } =>
                    ((1 << elem_a as u8) | (1 << elem_b as u8), 2),
                EnergyProvision::ElementConditionShield(e) | EnergyProvision::ElementFreeRetreat(e)
                | EnergyProvision::ElementBenchDamageShield(e)
                | EnergyProvision::ElementActiveDamageBonus { element: e, .. } => (1 << e as u8, 1),
                EnergyProvision::ReturnAfterHostAttackDiscard => (1 << Element::Colorless as u8, 1),
                EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard => (1 << Element::Colorless as u8, 3),
            }
        };
        Self {
            supertype: def.supertype as u8,
            stage: def.stage.map_or(255, |s| s as u8),
            element: def.element as u8,
            max_hp: def.hp,
            base_retreat: def.retreat_cost,
            prize_value: def.prize_value,
            rule_box: def.has_rule_box,
            tera: def.is_tera,
            ace_spec: def.is_ace_spec,
            energy_provides,
            energy_amount,
            trainer_kind: def.trainer_kind.map_or(255, |k| k as u8),
        }
    }
}

/// External vocabulary supplied at pool creation.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct VocabRemap {
    /// Fallback ext id indexed by `CardDefId.0` (used when a physical card has no
    /// printing-specific id, e.g. CTDE bags).
    pub card_def_to_ext: Vec<i32>,
    /// Sorted by ext id: `(ext_card_id, [atk0_ext_id, atk1_ext_id])`.
    pub attack_by_ext: Vec<(i32, [i32; 2])>,
    /// Indexed by `CardDefId.0`.
    pub card_meta: Vec<CardObsMeta>,
}

impl VocabRemap {
    /// Identity vocabulary over `defs`: `ext = def_id + 1` (so `0` stays "unknown"),
    /// attack ids derived from definitions, metadata from definitions.
    pub fn identity(defs: &[CardDef]) -> Self {
        Self {
            card_def_to_ext: defs.iter().map(|d| i32::from(d.id.0) + 1).collect(),
            attack_by_ext: Vec::new(),
            card_meta: defs.iter().map(CardObsMeta::from_def).collect(),
        }
    }

    /// Validate against the admitted definition count and sort `attack_by_ext`.
    pub fn validated(mut self, n_defs: usize) -> Result<Self, EnvError> {
        if self.card_def_to_ext.len() != n_defs || self.card_meta.len() != n_defs {
            return Err(EnvError::InvalidArg(
                "vocab card_def_to_ext / card_meta length must equal card count",
            ));
        }
        self.attack_by_ext.sort_unstable_by_key(|e| e.0);
        if self.attack_by_ext.windows(2).any(|w| w[0].0 == w[1].0) {
            return Err(EnvError::InvalidArg("attack_by_ext has duplicate ext ids"));
        }
        Ok(self)
    }

    #[inline]
    pub fn ext_of_def(&self, def: CardDefId) -> i32 {
        self.card_def_to_ext.get(def.0 as usize).copied().unwrap_or(0)
    }

    #[inline]
    pub fn meta(&self, def: CardDefId) -> CardObsMeta {
        self.card_meta.get(def.0 as usize).copied().unwrap_or_default()
    }

    /// Attack id of attack `idx` on the printing `ext_id`.
    /// When an external `attack_by_ext` table is supplied, unmapped printings return `0`
    /// (unknown/padding) rather than fabricating a definition-derived id that could collide
    /// with another card's real attack id. Synthetic callers with an empty table fall back
    /// to `2 * def + idx + 1`.
    pub fn attack_id(&self, ext_id: i32, def: CardDefId, idx: usize) -> i32 {
        if self.attack_by_ext.is_empty() {
            return 2 * i32::from(def.0) + idx as i32 + 1;
        }
        match self.attack_by_ext.binary_search_by_key(&ext_id, |e| e.0) {
            Ok(i) => self.attack_by_ext[i].1[idx.min(1)],
            Err(_) => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditional_provisions_encode_possible_types_and_units() {
        let mut def = CardDef::basic_energy(CardDefId(0), 1, Element::Colorless);
        for (provision, mask, units) in [
            (EnergyProvision::TraitRestrictedDual { trait_mask: 1, elem_a: Element::Fire, elem_b: Element::Grass }, 6, 2),
            (EnergyProvision::BasicHostAnyElement, (1 << Element::COUNT) - 1, 1),
            (EnergyProvision::ElementConditionShield(Element::Water), 1 << Element::Water as u8, 1),
            (EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard, 1, 3),
        ] {
            def.energy_provision = provision;
            let meta = CardObsMeta::from_def(&def);
            assert_eq!((meta.energy_provides, meta.energy_amount), (mask, units));
        }
    }

    #[test]
    fn attack_lookup_prefers_printing_and_returns_zero_when_unmapped_in_external_table() {
        let v = VocabRemap {
            card_def_to_ext: vec![1, 2],
            attack_by_ext: vec![(500, [70, 71]), (100, [10, 11])],
            card_meta: vec![CardObsMeta::default(); 2],
        }
        .validated(2)
        .unwrap();
        assert_eq!(v.attack_id(500, CardDefId(1), 1), 71);
        assert_eq!(v.attack_id(100, CardDefId(1), 0), 10);
        // Unmapped printing in an external table must return 0 (never fabricate a colliding id).
        assert_eq!(v.attack_id(999, CardDefId(1), 0), 0);

        // Synthetic callers with an empty external table still use deterministic fallback ids.
        let synth = VocabRemap {
            card_def_to_ext: vec![1, 2],
            attack_by_ext: Vec::new(),
            card_meta: vec![CardObsMeta::default(); 2],
        }
        .validated(2)
        .unwrap();
        assert_eq!(synth.attack_id(999, CardDefId(1), 0), 3);
    }

    #[test]
    fn validation_rejects_length_mismatch_and_duplicates() {
        let v = VocabRemap {
            card_def_to_ext: vec![1],
            attack_by_ext: vec![],
            card_meta: vec![],
        };
        assert!(v.validated(1).is_err());
        let v = VocabRemap {
            card_def_to_ext: vec![1],
            attack_by_ext: vec![(5, [0, 0]), (5, [1, 1])],
            card_meta: vec![CardObsMeta::default()],
        };
        assert!(v.validated(1).is_err());
    }
}
