//! Separable Standard competitive card definitions, mechanic-category registry,
//! and Limitless / PTCGL decklist import boundary.
//!
//! See `docs/PROVENANCE.md` for independent authoring and `ruling_ref` gates.

pub mod author;
pub mod tier1a_dragapult_alakazam;
pub mod tier1b_dark_psychic_techs;
pub mod tier1b_fighting_rock_mega;
pub mod tier1b_grass_tera_box;
pub mod tier2a_dusknoir_psychic_techs;
pub mod tier2b_talonflame_rayquaza_fighting;
pub mod tier2c_basic_box_dhelmise;
pub mod tier2d_zoroark_sharpedo_dark;
pub mod tier3a_rayquaza_zoroark_dark;
pub mod tier3b_basic_box_bolt;
pub mod tier3c_meganium_hydrapple_grass;
pub mod tier3d_excadrill_metal_techs;
pub mod tier3e_crustle_water_festival;
pub mod tier3f_beedrill_grimmsnarl_support;
pub mod tier3g_charizard_ceruledge_yanmega;
pub mod tier3h_ethan_cynthia_core;
pub mod tier3i_rocket_core;
pub mod tier3j_trainers_and_techs;
pub mod tier3k_hop_iono_lightning;
pub mod tier3l_mega_and_misc_techs;
pub mod tier4a_rocket_and_festival_m7b;
pub mod tier4b_special_energy_and_checkup_m7b;
pub mod tier4c_arboliva_okidogi_lopunny_gengar;
pub mod tier4d_chandelure_noctowl_eevee_trainers;
pub mod tier4e_bellibolt_dragonite_hydreigon_abomasnow;
pub mod tier4f_archaludon_mamoswine_doublade_cinccino;
pub mod tier4g_decidueye_palafin_eelektross_sinistcha;
pub mod tier4h_azumarill_slaking_slowking;
pub mod tier4i_misc_basics_and_evos;
pub mod tier4j_remaining_trainers;
pub mod tier5a_top_trainers_and_stadiums;
pub mod tier5b_remaining_trainers_tools_stadiums;
pub mod tier5c_tail_trainers_and_tyme;
mod tier5d_grass_megas_and_sinistcha;
pub mod tier5e_eevee_box_and_megas;
mod tier5f_metal_rocket_and_fighting;
pub mod tier5g_ghost_fire_psychic;
pub mod tier5h_lightning_water_dragon;
mod tier5i_colorless_water_tail;
pub mod worlds_2026;

pub use author::compile_standard_card_pool;

pub mod traits {
    pub const TRAIT_N: u32 = 1 << 0;
    pub const TRAIT_TEAM_ROCKET: u32 = 1 << 1;
    pub const TRAIT_MEGA: u32 = 1 << 2;
    pub const TRAIT_TERA: u32 = 1 << 3;
    pub const TRAIT_ANCIENT: u32 = 1 << 4;
    pub const TRAIT_FUTURE: u32 = 1 << 5;
    pub const TRAIT_HIDE_N_SNEAK: u32 = 1 << 6;
    pub const TRAIT_ETHAN: u32 = 1 << 7;
    pub const TRAIT_HOP: u32 = 1 << 8;
    pub const TRAIT_IONO: u32 = 1 << 9;
    pub const TRAIT_LILLIE: u32 = 1 << 10;
    pub const TRAIT_MARNIE: u32 = 1 << 11;
    pub const TRAIT_STEVEN: u32 = 1 << 12;
    pub const TRAIT_CYNTHIA: u32 = 1 << 13;
    pub const TRAIT_FESTIVAL: u32 = 1 << 14;
}


pub mod decklist;
#[cfg(test)]
pub(crate) mod test_harness;
mod worlds_2026_entries;

pub use decklist::{
    DecklistError, DecklistLine, ResolvedDeck, WORLDS_2026_CASSIRAGA_ALAKAZAM_DECKLIST,
    WORLDS_2026_HEDRICK_DRAGAPULT_DECKLIST, parse_and_validate_standard_deck, parse_decklist,
    resolve_card_index,
};
pub use worlds_2026_entries::{PRINTING_ALIASES, V01_WORLDS_2026_CARDS};

use prizeline_dsl::{
    CardSupertype, CreatureStage, EffectCategory, ElementType, EnergyKind, RulingRef, TrainerKind,
};

/// Canonical printing identity parsed from Limitless / PTCGL decklist lines.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PrintingId {
    pub set_code: String,
    pub collector_number: String,
}

impl PrintingId {
    pub fn new(set_code: impl Into<String>, collector_number: impl Into<String>) -> Self {
        Self {
            set_code: set_code.into().to_ascii_uppercase(),
            collector_number: collector_number.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardVerificationStatus {
    Draft,
    Verified,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardProvenance {
    pub status: CardVerificationStatus,
    pub ruling: RulingRef,
}

/// Structural descriptor for a canonical Standard card in the v0.1 registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandardCardEntry {
    pub canonical_name: &'static str,
    pub canonical_set: &'static str,
    pub canonical_number: &'static str,
    pub supertype: CardSupertype,
    pub stage: Option<CreatureStage>,
    pub trainer_kind: Option<TrainerKind>,
    pub energy_kind: Option<EnergyKind>,
    pub element: Option<ElementType>,
    pub hp: u16,
    pub prize_value: u8,
    pub trait_mask: u32,
    pub has_rule_box: bool,
    pub is_ace_spec: bool,
    pub is_tera: bool,
    pub categories: &'static [EffectCategory],
    pub provenance: CardProvenance,
}

impl StandardCardEntry {
    pub fn is_basic_energy(&self) -> bool {
        self.supertype == CardSupertype::Energy && self.energy_kind == Some(EnergyKind::Basic)
    }

    pub fn is_basic_pokemon(&self) -> bool {
        self.supertype == CardSupertype::Creature && self.stage == Some(CreatureStage::Basic)
    }
}


pub(crate) const fn card_ref(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Draft,
        ruling: RulingRef { source, note },
    }
}

pub(crate) const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

/// Functional reprint of a specific canonical printing.
pub struct PrintingAlias {
    pub set: &'static str,
    pub number: &'static str,
    pub canonical_set: &'static str,
    pub canonical_number: &'static str,
}

pub(crate) const fn alias(
    set: &'static str,
    number: &'static str,
    canonical_set: &'static str,
    canonical_number: &'static str,
) -> PrintingAlias {
    PrintingAlias {
        set,
        number,
        canonical_set,
        canonical_number,
    }
}

struct CardShard {
    entries: &'static [StandardCardEntry],
    aliases: &'static [PrintingAlias],
    author_card:
        fn(&StandardCardEntry) -> Option<Result<author::CardDraft, prizeline_dsl::BuildError>>,
}

const SHARDS: &[CardShard] = &[
    CardShard {
        entries: V01_WORLDS_2026_CARDS,
        aliases: &[],
        author_card: worlds_2026::author_card,
    },
    CardShard {
        entries: tier1a_dragapult_alakazam::ENTRIES,
        aliases: tier1a_dragapult_alakazam::PRINTING_ALIASES,
        author_card: tier1a_dragapult_alakazam::author_card,
    },
    CardShard {
        entries: tier1b_fighting_rock_mega::ENTRIES,
        aliases: tier1b_fighting_rock_mega::PRINTING_ALIASES,
        author_card: tier1b_fighting_rock_mega::author_card,
    },
    CardShard {
        entries: tier1b_grass_tera_box::ENTRIES,
        aliases: tier1b_grass_tera_box::PRINTING_ALIASES,
        author_card: tier1b_grass_tera_box::author_card,
    },
    CardShard {
        entries: tier1b_dark_psychic_techs::ENTRIES,
        aliases: tier1b_dark_psychic_techs::PRINTING_ALIASES,
        author_card: tier1b_dark_psychic_techs::author_card,
    },
    CardShard {
        entries: tier2a_dusknoir_psychic_techs::ENTRIES,
        aliases: tier2a_dusknoir_psychic_techs::PRINTING_ALIASES,
        author_card: tier2a_dusknoir_psychic_techs::author_card,
    },
    CardShard {
        entries: tier2b_talonflame_rayquaza_fighting::ENTRIES,
        aliases: tier2b_talonflame_rayquaza_fighting::PRINTING_ALIASES,
        author_card: tier2b_talonflame_rayquaza_fighting::author_card,
    },
    CardShard {
        entries: tier2c_basic_box_dhelmise::ENTRIES,
        aliases: tier2c_basic_box_dhelmise::PRINTING_ALIASES,
        author_card: tier2c_basic_box_dhelmise::author_card,
    },
    CardShard {
        entries: tier2d_zoroark_sharpedo_dark::ENTRIES,
        aliases: tier2d_zoroark_sharpedo_dark::PRINTING_ALIASES,
        author_card: tier2d_zoroark_sharpedo_dark::author_card,
    },
    CardShard {
        entries: tier3a_rayquaza_zoroark_dark::ENTRIES,
        aliases: tier3a_rayquaza_zoroark_dark::PRINTING_ALIASES,
        author_card: tier3a_rayquaza_zoroark_dark::author_card,
    },
    CardShard {
        entries: tier3b_basic_box_bolt::ENTRIES,
        aliases: tier3b_basic_box_bolt::PRINTING_ALIASES,
        author_card: tier3b_basic_box_bolt::author_card,
    },
    CardShard {
        entries: tier3c_meganium_hydrapple_grass::ENTRIES,
        aliases: tier3c_meganium_hydrapple_grass::PRINTING_ALIASES,
        author_card: tier3c_meganium_hydrapple_grass::author_card,
    },
    CardShard {
        entries: tier3d_excadrill_metal_techs::ENTRIES,
        aliases: tier3d_excadrill_metal_techs::PRINTING_ALIASES,
        author_card: tier3d_excadrill_metal_techs::author_card,
    },
    CardShard {
        entries: tier3e_crustle_water_festival::ENTRIES,
        aliases: tier3e_crustle_water_festival::PRINTING_ALIASES,
        author_card: tier3e_crustle_water_festival::author_card,
    },
    CardShard {
        entries: tier3f_beedrill_grimmsnarl_support::ENTRIES,
        aliases: tier3f_beedrill_grimmsnarl_support::PRINTING_ALIASES,
        author_card: tier3f_beedrill_grimmsnarl_support::author_card,
    },
    CardShard {
        entries: tier3g_charizard_ceruledge_yanmega::ENTRIES,
        aliases: tier3g_charizard_ceruledge_yanmega::PRINTING_ALIASES,
        author_card: tier3g_charizard_ceruledge_yanmega::author_card,
    },
    CardShard {
        entries: tier3h_ethan_cynthia_core::ENTRIES,
        aliases: tier3h_ethan_cynthia_core::PRINTING_ALIASES,
        author_card: tier3h_ethan_cynthia_core::author_card,
    },
    CardShard {
        entries: tier3i_rocket_core::ENTRIES,
        aliases: tier3i_rocket_core::PRINTING_ALIASES,
        author_card: tier3i_rocket_core::author_card,
    },
    CardShard {
        entries: tier3j_trainers_and_techs::ENTRIES,
        aliases: tier3j_trainers_and_techs::PRINTING_ALIASES,
        author_card: tier3j_trainers_and_techs::author_card,
    },
    CardShard {
        entries: tier3k_hop_iono_lightning::ENTRIES,
        aliases: tier3k_hop_iono_lightning::PRINTING_ALIASES,
        author_card: tier3k_hop_iono_lightning::author_card,
    },
    CardShard {
        entries: tier3l_mega_and_misc_techs::ENTRIES,
        aliases: tier3l_mega_and_misc_techs::PRINTING_ALIASES,
        author_card: tier3l_mega_and_misc_techs::author_card,
    },
    CardShard {
        entries: tier4a_rocket_and_festival_m7b::ENTRIES,
        aliases: tier4a_rocket_and_festival_m7b::PRINTING_ALIASES,
        author_card: tier4a_rocket_and_festival_m7b::author_card,
    },
    CardShard {
        entries: tier4b_special_energy_and_checkup_m7b::ENTRIES,
        aliases: tier4b_special_energy_and_checkup_m7b::PRINTING_ALIASES,
        author_card: tier4b_special_energy_and_checkup_m7b::author_card,
    },
    CardShard {
        entries: tier4c_arboliva_okidogi_lopunny_gengar::ENTRIES,
        aliases: tier4c_arboliva_okidogi_lopunny_gengar::PRINTING_ALIASES,
        author_card: tier4c_arboliva_okidogi_lopunny_gengar::author_card,
    },
    CardShard {
        entries: tier4d_chandelure_noctowl_eevee_trainers::ENTRIES,
        aliases: tier4d_chandelure_noctowl_eevee_trainers::PRINTING_ALIASES,
        author_card: tier4d_chandelure_noctowl_eevee_trainers::author_card,
    },
    CardShard {
        entries: tier4e_bellibolt_dragonite_hydreigon_abomasnow::ENTRIES,
        aliases: tier4e_bellibolt_dragonite_hydreigon_abomasnow::PRINTING_ALIASES,
        author_card: tier4e_bellibolt_dragonite_hydreigon_abomasnow::author_card,
    },
    CardShard {
        entries: tier4f_archaludon_mamoswine_doublade_cinccino::ENTRIES,
        aliases: tier4f_archaludon_mamoswine_doublade_cinccino::PRINTING_ALIASES,
        author_card: tier4f_archaludon_mamoswine_doublade_cinccino::author_card,
    },
    CardShard {
        entries: tier4g_decidueye_palafin_eelektross_sinistcha::ENTRIES,
        aliases: tier4g_decidueye_palafin_eelektross_sinistcha::PRINTING_ALIASES,
        author_card: tier4g_decidueye_palafin_eelektross_sinistcha::author_card,
    },
    CardShard {
        entries: tier4h_azumarill_slaking_slowking::ENTRIES,
        aliases: tier4h_azumarill_slaking_slowking::PRINTING_ALIASES,
        author_card: tier4h_azumarill_slaking_slowking::author_card,
    },
    CardShard {
        entries: tier4i_misc_basics_and_evos::ENTRIES,
        aliases: tier4i_misc_basics_and_evos::PRINTING_ALIASES,
        author_card: tier4i_misc_basics_and_evos::author_card,
    },
    CardShard {
        entries: tier4j_remaining_trainers::ENTRIES,
        aliases: tier4j_remaining_trainers::PRINTING_ALIASES,
        author_card: tier4j_remaining_trainers::author_card,
    },
    CardShard {
        entries: tier5a_top_trainers_and_stadiums::ENTRIES,
        aliases: tier5a_top_trainers_and_stadiums::PRINTING_ALIASES,
        author_card: tier5a_top_trainers_and_stadiums::author_card,
    },
    CardShard {
        entries: tier5b_remaining_trainers_tools_stadiums::ENTRIES,
        aliases: tier5b_remaining_trainers_tools_stadiums::PRINTING_ALIASES,
        author_card: tier5b_remaining_trainers_tools_stadiums::author_card,
    },
    CardShard {
        entries: tier5c_tail_trainers_and_tyme::ENTRIES,
        aliases: tier5c_tail_trainers_and_tyme::PRINTING_ALIASES,
        author_card: tier5c_tail_trainers_and_tyme::author_card,
    },
    tier5d_grass_megas_and_sinistcha::SHARD,
    CardShard {
        entries: tier5e_eevee_box_and_megas::ENTRIES,
        aliases: tier5e_eevee_box_and_megas::PRINTING_ALIASES,
        author_card: tier5e_eevee_box_and_megas::author_card,
    },
    CardShard {
        entries: tier5f_metal_rocket_and_fighting::ENTRIES,
        aliases: tier5f_metal_rocket_and_fighting::PRINTING_ALIASES,
        author_card: tier5f_metal_rocket_and_fighting::author_card,
    },
    CardShard {
        entries: tier5g_ghost_fire_psychic::ENTRIES,
        aliases: tier5g_ghost_fire_psychic::PRINTING_ALIASES,
        author_card: tier5g_ghost_fire_psychic::author_card,
    },
    CardShard {
        entries: tier5h_lightning_water_dragon::ENTRIES,
        aliases: tier5h_lightning_water_dragon::PRINTING_ALIASES,
        author_card: tier5h_lightning_water_dragon::author_card,
    },
    CardShard {
        entries: tier5i_colorless_water_tail::ENTRIES,
        aliases: tier5i_colorless_water_tail::PRINTING_ALIASES,
        author_card: tier5i_colorless_water_tail::author_card,
    },
];

/// The dense definition index follows shard order, starting with the Worlds pool.
pub fn all_standard_cards() -> &'static [StandardCardEntry] {
    static CARDS: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    CARDS.get_or_init(|| {
        SHARDS
            .iter()
            .flat_map(|shard| shard.entries.iter().cloned())
            .collect()
    })
}

pub fn resolve_printing(printing: &PrintingId) -> Option<usize> {
    let cards = all_standard_cards();
    let canonical_index = |set: &str, number: &str| {
        cards.iter().position(|entry| {
            entry.canonical_set.eq_ignore_ascii_case(set)
                && entry.canonical_number.eq_ignore_ascii_case(number)
        })
    };
    let matches = |set: &str, number: &str| {
        set.eq_ignore_ascii_case(&printing.set_code)
            && number.eq_ignore_ascii_case(&printing.collector_number)
    };
    if let Some(idx) = canonical_index(&printing.set_code, &printing.collector_number) {
        return Some(idx);
    }
    if let Some(alias) = SHARDS
        .iter()
        .flat_map(|shard| shard.aliases)
        .find(|a| matches(a.set, a.number))
    {
        return canonical_index(alias.canonical_set, alias.canonical_number);
    }
    let &(_, _, name) = PRINTING_ALIASES
        .iter()
        .find(|&&(set, number, _)| matches(set, number))?;
    V01_WORLDS_2026_CARDS
        .iter()
        .position(|entry| entry.canonical_name == name)
}

pub fn lookup_card(printing: &PrintingId) -> Option<&'static StandardCardEntry> {
    resolve_printing(printing).map(|idx| &all_standard_cards()[idx])
}

/// Every supported printing as `"SET-NUM"` mapped to the `"SET-NUM"` of the canonical
/// printing it resolves to: canonical entries map to themselves, reprint aliases to their
/// target. Resolution goes through `resolve_printing`, so the map agrees with deck import.
pub fn printing_catalog() -> std::collections::BTreeMap<String, String> {
    let keys = all_standard_cards()
        .iter()
        .map(|e| (e.canonical_set, e.canonical_number))
        .chain(SHARDS.iter().flat_map(|s| s.aliases).map(|a| (a.set, a.number)))
        .chain(PRINTING_ALIASES.iter().map(|&(set, number, _)| (set, number)));
    let mut out = std::collections::BTreeMap::new();
    for (set, number) in keys {
        let printing = PrintingId::new(set, number);
        let target = lookup_card(&printing).expect("catalog printing must resolve");
        out.insert(
            format!("{}-{}", printing.set_code, printing.collector_number),
            format!("{}-{}", target.canonical_set, target.canonical_number),
        );
    }
    out
}

/// `printing_catalog` as a JSON object with keys in sorted order.
pub fn printing_catalog_json() -> String {
    fn quoted(s: &str) -> String {
        let mut out = String::with_capacity(s.len() + 2);
        out.push('"');
        for c in s.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    }
    let body: Vec<String> = printing_catalog()
        .iter()
        .map(|(k, v)| format!("  {}: {}", quoted(k), quoted(v)))
        .collect();
    format!("{{\n{}\n}}", body.join(",\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn verification_status_distinguishes_draft_and_verified() {
        let p = CardProvenance {
            status: CardVerificationStatus::Draft,
            ruling: RulingRef {
                source: "official-rulebook-2026-02",
                note: "placeholder provenance contract",
            },
        };
        assert_ne!(p.status, CardVerificationStatus::Verified);
    }

    #[test]
    fn pinned_worlds_2026_finals_decklists_parse_and_validate() {
        let hedrick = parse_and_validate_standard_deck(WORLDS_2026_HEDRICK_DRAGAPULT_DECKLIST)
            .expect("Hedrick Dragapult ex decklist must validate");
        assert_eq!(hedrick.total_cards(), 60);
        assert_eq!(hedrick.entries.len(), 24);

        let cassiraga = parse_and_validate_standard_deck(WORLDS_2026_CASSIRAGA_ALAKAZAM_DECKLIST)
            .expect("Cassiraga Alakazam/Dudunsparce decklist must validate");
        assert_eq!(cassiraga.total_cards(), 60);
        assert_eq!(cassiraga.entries.len(), 25);

        // Verify exact union size (42 unique canonical cards across both decks).
        let mut union = HashSet::new();
        for &(idx, _) in hedrick.entries.iter().chain(cassiraga.entries.iter()) {
            union.insert(idx);
        }
        assert_eq!(union.len(), 42);
        assert_eq!(V01_WORLDS_2026_CARDS.len(), 42);
    }

    #[test]
    fn printing_catalog_covers_canonicals_and_aliases_and_agrees_with_lookup() {
        let catalog = printing_catalog();
        for entry in all_standard_cards() {
            let key = format!("{}-{}", entry.canonical_set.to_ascii_uppercase(), entry.canonical_number);
            assert!(catalog.contains_key(&key), "{key}");
        }
        let alias_count = SHARDS.iter().map(|s| s.aliases.len()).sum::<usize>() + PRINTING_ALIASES.len();
        assert!(alias_count > 0);
        for (set, number) in SHARDS
            .iter()
            .flat_map(|s| s.aliases)
            .map(|a| (a.set, a.number))
            .chain(PRINTING_ALIASES.iter().map(|&(set, number, _)| (set, number)))
        {
            assert!(catalog.contains_key(&format!("{}-{number}", set.to_ascii_uppercase())));
        }
        for (key, value) in &catalog {
            let (set, number) = key.split_once('-').expect("SET-NUM key");
            let (cset, cnum) = value.split_once('-').expect("SET-NUM value");
            let entry = lookup_card(&PrintingId::new(set, number)).expect("key resolves");
            assert_eq!((entry.canonical_set, entry.canonical_number), (cset, cnum), "{key}");
            // Canonical targets are fixed points.
            assert_eq!(catalog.get(value), Some(value), "{value}");
        }
        let json = printing_catalog_json();
        assert!(json.starts_with("{\n") && json.ends_with("\n}"));
        assert_eq!(json.matches("\": \"").count(), catalog.len());
    }

    #[test]
    fn ptcgl_energy_and_reprint_aliases_resolve() {
        let sample = "\
Pokémon: 1
4 Dreepy TWM 128

Trainer: 4
4 Boss's Orders PAL 172 PH

Energy: 52
20 Basic {R} Energy SVE 10
20 Basic {D} Energy Energy 15
12 Basic {P} Energy MEE 13
Total Cards: 60
";
        let deck = parse_and_validate_standard_deck(sample).expect("PTCGL alias deck validates");
        assert_eq!(deck.total_cards(), 60);
    }

    #[test]
    fn validator_rejects_two_ace_specs_and_five_of_same_name() {
        let two_ace_specs = "\
4 Dreepy TWM 128
1 Unfair Stamp TWM 165
1 Enriching Energy SSP 191
54 Psychic Energy MEE 13
";
        assert_eq!(
            parse_and_validate_standard_deck(two_ace_specs),
            Err(DecklistError::TooManyAceSpecs { count: 2 })
        );

        let five_copies = "\
4 Dreepy TWM 128
3 Boss's Orders MEG 114
2 Boss's Orders PAL 172
51 Psychic Energy MEE 13
";
        assert_eq!(
            parse_and_validate_standard_deck(five_copies),
            Err(DecklistError::TooManyCopies {
                card_name: "Boss's Orders".to_string(),
                count: 5,
            })
        );
    }

    #[test]
    fn every_registered_card_has_printing_specific_ruling_ref() {
        for card in all_standard_cards() {
            let expected_printing = format!("{}/{}", card.canonical_set, card.canonical_number);
            assert!(
                card.provenance.ruling.source.contains(&expected_printing),
                "card {} missing specific printing citation {}",
                card.canonical_name,
                expected_printing
            );
            assert!(!card.provenance.ruling.note.is_empty());
        }
    }
}
