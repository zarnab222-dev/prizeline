//! Decklist import, copy/ACE SPEC limits, reprint aliases, and random-play canaries.

use crate::test_harness::*;
use prizeline_core::{FormatConfig, MatchSpec};

/// Admits `p0`/`p1` into a Standard `MatchSpec`.
fn admit(p0: &[CardDefId], p1: &[CardDefId]) -> MatchSpec {
    let pool = crate::compile_standard_card_pool().unwrap();
    let format = FormatConfig::STANDARD_2026_02;
    MatchSpec::with_predicates(
        format,
        pool.card_defs,
        pool.programs,
        pool.predicates,
        p0,
        p1,
    )
    .expect("admitted")
}

#[test]
fn marill_reprint_shares_one_name_limit() {
    let deck = parse_and_validate_standard_deck(
        "2 Marill ASC 83\n2 Marill ASC 232\n4 Slowpoke SCR 57\n\
         2 Academy at Night SFA 54\n50 Psychic Energy MEE 5",
    )
    .unwrap();
    assert_eq!(deck.total_cards(), 60);
    let over = parse_and_validate_standard_deck(
        "3 Marill ASC 83\n2 Marill ASC 232\n55 Psychic Energy MEE 5",
    );
    assert!(over.is_err());
}

#[test]
fn mamoswine_family_enters_a_valid_standard_deck() {
    let deck = parse_and_validate_standard_deck(
        "2 Duraludon SCR 106\n4 Swinub JTG 77\n3 Piloswine JTG 78\n3 Mamoswine ex JTG 79\n\
         2 Honedge POR 56\n2 Beldum CRI 59\n2 Minccino CRI 72\n\
         2 Wooloo SCR 124\n20 Basic {F} Energy SVE 6\n10 Basic {M} Energy MEE 16\n\
         10 Basic {W} Energy SVE 3",
    )
    .unwrap();
    assert_eq!(deck.total_cards(), 60);
    let ids = crate::worlds_2026::resolved_deck_def_ids(&deck);
    assert_eq!(ids.iter().filter(|&&d| d == id("Swinub")).count(), 4);
    assert_eq!(ids.iter().filter(|&&d| d == id("Water Energy")).count(), 10);
    admit(&ids, &ids);
}

#[test]
fn iron_leaves_box_printings_and_aliases_share_name_limits() {
    let deck = parse_and_validate_standard_deck(
        "2 Iron Leaves ex TEF 25\n1 Iron Leaves ex PRE 176\n1 Iron Leaves ex SVP 128\n\
         3 Chien-Pao SSP 56\n1 Chien-Pao SVP 152\n2 Glass Trumpet SCR 135\n\
         1 Glass Trumpet PRE 110\n1 Glass Trumpet ASC 260\n3 Jirachi ex 30C 102\n\
         1 Jirachi ex 30C 155\n44 Grass Energy SVE 1",
    )
    .unwrap();
    let ids = crate::worlds_2026::resolved_deck_def_ids(&deck);
    for name in ["Iron Leaves ex", "Chien-Pao", "Glass Trumpet", "Jirachi ex"] {
        assert_eq!(ids.iter().filter(|&&d| d == id(name)).count(), 4, "{name}");
    }
    assert!(matches!(
        parse_and_validate_standard_deck(
            "4 Jirachi ex 30C 102\n1 Jirachi ex 30C 155\n55 Grass Energy SVE 1"
        ),
        Err(crate::DecklistError::TooManyCopies { .. })
    ));
}

#[test]
fn ogerpon_crown_koraidon_box_printings_and_aliases_share_name_limits() {
    let deck = parse_and_validate_standard_deck(
        "1 Wellspring Mask Ogerpon ex TWM 64\n1 Wellspring Mask Ogerpon ex TWM 194\n\
         1 Wellspring Mask Ogerpon ex PRE 27\n1 Wellspring Mask Ogerpon ex PRE 152\n\
         2 Iron Crown ex TEF 81\n1 Iron Crown ex SVP 146\n1 Iron Crown ex PRE 158\n\
         4 Koraidon ex ASC 121\n4 Zeraora DRI 78\n3 Elgyem BLK 40\n1 Elgyem BLK 120\n\
         2 Aarune DLR 89\n1 Aarune DLR 125\n1 Aarune DLR 139\n36 Psychic Energy SVE 5",
    )
    .unwrap();
    let ids = crate::worlds_2026::resolved_deck_def_ids(&deck);
    for (label, want_id) in [
        ("Wellspring Mask Ogerpon ex", id("Wellspring Mask Ogerpon ex")),
        ("Iron Crown ex", id("Iron Crown ex")),
        ("Koraidon ex", pid("ASC", "121")),
        ("Zeraora", pid("DRI", "78")),
        ("Elgyem", pid("BLK", "40")),
        ("Aarune", id("Aarune")),
    ] {
        assert_eq!(ids.iter().filter(|&&d| d == want_id).count(), 4, "{label}");
    }
    for (set, number) in [
        ("TWM", "213"),
        ("TEF", "191"),
        ("TEF", "206"),
        ("TEF", "216"),
    ] {
        assert!(lookup_card(&PrintingId::new(set, number)).is_some());
    }
    assert!(matches!(
        parse_and_validate_standard_deck(
            "4 Iron Crown ex TEF 81\n1 Iron Crown ex TEF 216\n55 Psychic Energy SVE 5"
        ),
        Err(crate::DecklistError::TooManyCopies { .. })
    ));
}

/// Registry invariant: `BenchAndRuleBox` filters (e.g. Zeraora's "Benched ex") and
/// Kieran's ex-only boost select exactly the printed targets only while every rule-box
/// creature is an ex and no V-family creature is registered.
#[test]
fn every_rule_box_creature_in_the_pool_is_an_ex_and_none_is_a_v() {
    for e in crate::all_standard_cards() {
        if e.supertype == prizeline_dsl::CardSupertype::Creature {
            let name = e.canonical_name;
            assert_eq!(e.has_rule_box, name.ends_with(" ex"), "{name}");
            assert!(
                ![" V", " VSTAR", " VMAX"].iter().any(|v| name.ends_with(v)),
                "{name}"
            );
        }
    }
}

/// Registry invariant: Team Rocket's Supporter filters key on the trait bit, which must
/// match the printed name.
#[test]
fn team_rocket_supporter_trait_matches_the_name() {
    let mut rockets = 0;
    for e in crate::all_standard_cards() {
        if e.trainer_kind == Some(prizeline_dsl::TrainerKind::Supporter) {
            let named = e.canonical_name.starts_with("Team Rocket's");
            assert_eq!(
                e.trait_mask & crate::traits::TRAIT_TEAM_ROCKET != 0,
                named,
                "{}",
                e.canonical_name
            );
            rockets += usize::from(named);
        }
    }
    assert!(rockets > 0);
}

#[test]
fn top_trainer_reprints_import_as_their_canonical_printings() {
    let deck = parse_and_validate_standard_deck(
        "4 Rellor TEF 23\n\
         1 Kieran TWM 154\n1 Kieran TWM 206\n1 Kieran TWM 218\n1 Kieran PRE 174\n\
         1 Black Belt's Training JTG 145\n1 Black Belt's Training SVP 220\n1 Black Belt's Training PRE 98\n\
         1 Black Belt's Training ASC 255\n1 Team Rocket's Factory DRI 173\n1 Team Rocket's Factory ASC 203\n\
         1 Xerosic's Machinations SFA 64\n1 Xerosic's Machinations SFA 89\n1 Nighttime Mine ASC 197\n\
         1 Gladion's Final Battle PBL 77\n1 Gladion's Final Battle PBL 108\n1 Gladion's Final Battle PBL 118\n\
         1 Dark Bell PBL 75\n1 Dark Bell PBL 106\n\
         1 Clemont's Quick Wit SSP 167\n1 Clemont's Quick Wit SSP 229\n1 Clemont's Quick Wit SSP 243\n\
         1 Powerglass SFA 63\n1 Powerglass SFA 97\n\
         1 AZ's Tranquility CRI 76\n1 AZ's Tranquility CRI 106\n1 AZ's Tranquility CRI 120\n\
         30 Grass Energy MEE 9",
    )
    .unwrap();
    let deck = crate::worlds_2026::resolved_deck_def_ids(&deck);
    let mut at = 4;
    for (name, n) in [
        ("Kieran", 4),
        ("Black Belt's Training", 4),
        ("Team Rocket's Factory", 2),
        ("Xerosic's Machinations", 2),
        ("Nighttime Mine", 1),
        ("Gladion's Final Battle", 3),
        ("Dark Bell", 2),
        ("Clemont's Quick Wit", 3),
        ("Powerglass", 2),
        ("AZ's Tranquility", 3),
    ] {
        assert!(deck[at..at + n].iter().all(|&d| d == id(name)), "{name}");
        at += n;
    }
    assert_eq!(at, 30);
    admit(&deck, &deck);
    for alias in ["TWM 154", "TWM 206", "TWM 218", "PRE 113", "PRE 174"] {
        assert_eq!(printed(alias).0, id("Kieran"), "{alias}");
    }
    for alias in [
        "JTG 143", "JTG 144", "SVP 219", "PRE 96", "PRE 97", "PRE 99",
    ] {
        assert_eq!(printed(alias).0, id("Black Belt's Training"), "{alias}");
    }
}

/// Registry invariant: Fan Call admits Colorless creatures of any Stage with HP <= 100;
/// a Basic-only filter would wrongly exclude a pool member.
#[test]
fn a_colorless_evolution_with_at_most_100_hp_exists_for_fan_call() {
    let pool = crate::compile_standard_card_pool().unwrap();
    assert!(
        pool.card_defs
            .iter()
            .any(|d| d.supertype == prizeline_core::Supertype::Creature
                && d.element == Element::Colorless
                && d.stage != Some(prizeline_core::Stage::Basic)
                && d.hp <= 100)
    );
}

const BOLT_DHELMISE_LIST: &str = "\
Pokémon: 32
4 Raging Bolt ex TEF 123
4 Passimian SSP 111
4 Tapu Koko ex JTG 51
4 Teal Mask Ogerpon ex TWM 25
4 Poltchageist PBL 5
4 Sinistcha PBL 6
4 Shuppet PBL 33
4 Banette PBL 34

Trainer: 8
4 Pokégear 3.0 SVI 186
4 Naveen POR 79

Energy: 20
7 Lightning Energy MEE 12
7 Fighting Energy MEE 14
6 Grass Energy MEE 9
Total Cards: 60
";

#[test]
fn bolt_box_reprints_import_as_their_canonical_printing_under_one_name_limit() {
    let canonical = parse_and_validate_standard_deck(BOLT_DHELMISE_LIST);
    assert_eq!(canonical.as_ref().unwrap().total_cards(), 60);
    let ids = crate::worlds_2026::resolved_deck_def_ids(canonical.as_ref().unwrap());
    let spec = admit(&ids, &ids);
    assert_eq!(spec.card_count, 120);
    for (name, printed, reprints) in [
        (
            "Raging Bolt ex",
            "TEF 123",
            &["TEF 196", "TEF 208", "TEF 218", "PRE 166", "SVP 145"][..],
        ),
        ("Pokégear 3.0", "SVI 186", &["BLK 84"]),
        (
            "Teal Mask Ogerpon ex",
            "TWM 25",
            &[
                "TWM 190", "TWM 211", "TWM 221", "PRE 12", "PRE 145", "PRE 177", "SVP 166",
            ],
        ),
        ("Naveen", "POR 79", &["POR 112"]),
    ] {
        for reprint in reprints {
            let list = BOLT_DHELMISE_LIST
                .replace(&format!("{name} {printed}"), &format!("{name} {reprint}"));
            assert_ne!(list, BOLT_DHELMISE_LIST);
            assert_eq!(
                parse_and_validate_standard_deck(&list),
                canonical,
                "{reprint}"
            );
        }
    }
    // A fifth copy across canonical + reprint printings is rejected by name.
    let five =
        BOLT_DHELMISE_LIST.replace("7 Lightning", "6 Lightning") + "1 Raging Bolt ex PRE 166\n";
    assert!(parse_and_validate_standard_deck(&five).is_err());
    // Pre-Scarlet & Violet Pokégear prints are deliberately not aliased.
    for (set, number) in [("SSH", "174"), ("UNB", "182"), ("HS", "96")] {
        assert!(
            lookup_card(&PrintingId::new(set, number)).is_none(),
            "{set} {number}"
        );
    }
}

/// Registry invariant: rendered card text never names another card (Basic Energy and
/// the generic "Switch" excepted).
#[test]
fn rendered_card_text_never_leaks_a_card_name() {
    let pool = crate::compile_standard_card_pool().unwrap();
    let names: Vec<&str> = crate::all_standard_cards()
        .iter()
        .filter(|c| !c.is_basic_energy() && c.canonical_name != "Switch")
        .map(|c| c.canonical_name)
        .collect();
    let mut leaks = vec![];
    for (entry, text) in crate::all_standard_cards().iter().zip(&pool.card_text) {
        for other in names.iter().filter(|n| text.contains(*n)) {
            leaks.push(format!("{} -> {other}", entry.canonical_name));
        }
    }
    assert!(leaks.is_empty(), "{leaks:#?}");
}

/// Aliases whose canonical entry cites the alias printing in its ruling note.
#[test]
fn alias_targets_cite_the_alias_printing_in_their_ruling_note() {
    for (set, number) in [("MEG", "133"), ("MEG", "134"), ("SVI", "172")] {
        let entry = lookup_card(&PrintingId::new(set, number)).unwrap();
        let url = format!("https://limitlesstcg.com/cards/{set}/{number}");
        assert!(
            entry.provenance.ruling.note.contains(&url),
            "{set} {number}"
        );
    }
}

/// Registry invariant: only creatures carry the Marnie trait, so Spikemuth Gym's
/// Marnie search is creature-only.
#[test]
fn only_creatures_carry_the_marnie_trait() {
    let marnie: Vec<_> = crate::all_standard_cards()
        .iter()
        .filter(|e| e.trait_mask & crate::traits::TRAIT_MARNIE != 0)
        .collect();
    assert!(marnie.len() >= 2);
    assert!(
        marnie
            .iter()
            .all(|e| e.supertype == prizeline_dsl::CardSupertype::Creature)
    );
}

#[test]
fn bulbasaur_reprints_share_a_name_limit_and_max_rod_counts_as_an_ace_spec() {
    let deck = parse_and_validate_standard_deck(
        "2 Bulbasaur MEG 1\n2 Bulbasaur MEG 133\n1 Ivysaur MEG 134\n\
         2 Energy Search SVI 172\n1 Energy Search POR 72\n1 Max Rod PRE 116\n51 Grass Energy MEE 9",
    )
    .unwrap();
    let got = crate::worlds_2026::resolved_deck_def_ids(&deck);
    let want = [
        &[pid("MEG", "1"); 4][..],
        &[id("Ivysaur")],
        &[id("Energy Search"); 3],
        &[id("Max Rod")],
    ]
    .concat();
    assert_eq!(got[..9], want);
    assert_eq!(
        parse_and_validate_standard_deck(
            "4 Weedle CRI 1\n1 Max Rod PRE 116\n1 Unfair Stamp TWM 165\n54 Grass Energy MEE 9",
        ),
        Err(crate::DecklistError::TooManyAceSpecs { count: 2 })
    );
    assert_eq!(
        parse_and_validate_standard_deck(
            "3 Bulbasaur MEG 1\n2 Bulbasaur MEG 133\n55 Grass Energy MEE 9"
        ),
        Err(crate::DecklistError::TooManyCopies {
            card_name: "Bulbasaur".into(),
            count: 5
        })
    );
}

/// Registry invariant: Tera Orb filters on the Tera trait bit; every `is_tera` printing
/// must carry it.
#[test]
fn every_tera_printing_carries_the_tera_trait() {
    for e in crate::all_standard_cards() {
        let has_trait = e.trait_mask & crate::traits::TRAIT_TERA != 0;
        assert_eq!(
            e.is_tera, has_trait,
            "{} {}/{}",
            e.canonical_name, e.canonical_set, e.canonical_number
        );
    }
}

#[test]
fn noctowl_reprints_share_a_name_limit() {
    let deck = parse_and_validate_standard_deck(
        "4 Hoothoot SCR 114\n2 Noctowl SCR 115\n1 Noctowl PRE 78\n1 Noctowl SVP 141\n\
         4 Tera Orb SSP 189\n4 Eevee SFA 50\n4 Lillie's Cutiefly JTG 66\n4 Litwick PBL 36\n\
         4 Comfey SCR 63\n32 Psychic Energy MEE 13",
    )
    .unwrap();
    let deck = crate::worlds_2026::resolved_deck_def_ids(&deck);
    assert_eq!(deck.len(), 60);
    assert_eq!(deck.iter().filter(|&&d| d == pid("SCR", "115")).count(), 4);
}

/// Registry invariant: Kyurem's name-based Colress condition covers every printing.
#[test]
fn colresss_tenacity_is_the_only_colress_card() {
    for e in crate::all_standard_cards() {
        assert_eq!(
            e.canonical_name.contains("Colress"),
            e.canonical_name == "Colress's Tenacity"
        );
    }
}

#[test]
fn hedrick_dragapult_list_admits_with_dunsparce_and_judge_reprint_swaps() {
    let live = crate::WORLDS_2026_HEDRICK_DRAGAPULT_DECKLIST
        .replace("1 Dunsparce JTG 120", "1 Dunsparce TEF 128")
        .replace("1 Special Red Card CRI 82", "1 Judge POR 76");
    let deck = crate::worlds_2026::resolved_deck_def_ids(
        &parse_and_validate_standard_deck(&live).unwrap(),
    );
    assert_eq!(deck.len(), 60);
    for expected in [pid("POR", "76"), pid("TEF", "128")] {
        assert_eq!(deck.iter().filter(|&&d| d == expected).count(), 1);
    }
    assert_eq!(admit(&deck, &deck).card_count, 120);
}

#[test]
fn abra_printings_share_one_name_limit() {
    assert_ne!(pid("TWM", "80"), pid("MEG", "54"));
    assert!(matches!(
        parse_and_validate_standard_deck(
            "2 Abra TWM 80\n3 Abra MEG 54\n55 Psychic Energy MEE 13\n"
        ),
        Err(crate::DecklistError::TooManyCopies { count: 5, .. })
    ));
}

#[test]
fn ethan_cynthia_reprints_import_under_one_name_limit() {
    let deck = parse_and_validate_standard_deck(
        "2 Cynthia's Roselia DRI 7\n1 Cynthia's Roserade DRI 8\n1 Cynthia's Roserade DRI 184\n\
         2 Ethan's Cyndaquil DRI 32\n1 Ethan's Pichu DRI 71\n2 Frillish WHT 44\n2 Frillish WHT 126\n\
         49 Grass Energy MEE 9",
    )
    .unwrap();
    let ids = crate::worlds_2026::resolved_deck_def_ids(&deck);
    assert_eq!(
        ids.iter()
            .filter(|&&d| d == id("Cynthia's Roserade"))
            .count(),
        2
    );
    assert_eq!(ids.iter().filter(|&&d| d == id("Frillish")).count(), 4);
    admit(&ids, &ids);
}

#[test]
fn metal_techs_printings_and_aliases_enter_a_valid_standard_deck() {
    let deck = parse_and_validate_standard_deck(
        "2 Beldum TEF 113\n1 Metang TEF 114\n1 Metang SVP 90\n1 Genesect ex BLK 67\n\
         1 Genesect ex BLK 161\n1 Genesect ex BLK 169\n1 Mega Skarmory ex POR 55\n\
         1 Mega Skarmory ex POR 106\n1 Drilbur TEF 85\n1 Drilbur PBL 46\n\
         1 Mega Excadrill ex PBL 65\n1 Mega Excadrill ex PBL 103\n1 Riolu SCR 81\n\
         1 Team Rocket's Chingling DRI 85\n2 Jumbo Ice Cream PFL 91\n2 Jumbo Ice Cream CRI 109\n\
         2 Philippe CRI 79\n2 Philippe CRI 110\n2 Full Metal Lab TEF 148\n\
         2 Strange Timepiece MEG 128\n20 Basic {M} Energy MEE 16\n13 Basic {F} Energy SVE 6",
    )
    .unwrap();
    assert_eq!(deck.total_cards(), 60);
    let ids = crate::worlds_2026::resolved_deck_def_ids(&deck);
    for (def, copies) in [
        (id("Genesect ex"), 3),
        (id("Metal Energy"), 20),
        (id("Fighting Energy"), 13),
    ] {
        assert_eq!(ids.iter().filter(|&&d| d == def).count(), copies);
    }
    admit(&ids, &ids);
}

#[test]
fn empoleon_crustle_marnie_colress_janine_printings_enter_a_valid_standard_deck() {
    let deck = parse_and_validate_standard_deck(
        "1 Piplup PFL 27\n1 Prinplup PFL 28\n1 Empoleon ex PFL 70\n1 Empoleon ex PFL 114\n\
         1 Relicanth TEF 84\n1 Relicanth TEF 173\n2 Dwebble DRI 11\n1 Crustle DRI 12\n\
         1 Crustle DRI 186\n2 Marnie's Impidimp DRI 134\n1 Marnie's Morgrem DRI 135\n\
         1 Marnie's Grimmsnarl ex DRI 136\n1 Marnie's Grimmsnarl ex ASC 287\n\
         2 Colress's Tenacity SFA 57\n2 Colress's Tenacity SFA 87\n\
         1 Janine's Secret Art PRE 112\n1 Janine's Secret Art SFA 59\n\
         1 Janine's Secret Art SFA 88\n1 Janine's Secret Art PRE 173\n\
         2 Full Metal Lab TEF 148\n20 Basic {M} Energy MEE 16\n15 Basic {D} Energy MEE 15",
    )
    .unwrap();
    assert_eq!(deck.total_cards(), 60);
    let ids = crate::worlds_2026::resolved_deck_def_ids(&deck);
    for (name, copies) in [
        ("Empoleon ex", 2),
        ("Relicanth", 2),
        ("Crustle", 2),
        ("Marnie's Grimmsnarl ex", 2),
        ("Colress's Tenacity", 4),
        ("Janine's Secret Art", 4),
        ("Darkness Energy", 15),
    ] {
        assert_eq!(
            ids.iter().filter(|&&d| d == id(name)).count(),
            copies,
            "{name}"
        );
    }
    admit(&ids, &ids);
}

#[test]
fn riolu_lucario_and_piplup_mist_decklists_survive_random_play() {
    let fighting = "\
Pokémon: 13
4 Riolu ASC 112
3 Mega Lucario ex MEG 77
2 Lunatone MEP 4
2 Drilbur PBL 46
2 Piplup PFL 98
Trainer: 14
4 Fighting Gong MEG 168
4 Premium Power Pro MEG 124
4 Team Rocket's Petrel DRI 226
2 Gravity Mountain SSP 250
Energy: 33
4 Spiky Energy JTG 159
29 Basic {F} Energy SVE 14
";
    let metal = "\
4 Piplup PFL 27
4 Drilbur PBL 46
4 Team Rocket's Petrel ASC 207
4 Mist Energy TEF 161
4 Growing Grass Energy DLR 133
20 Metal Energy SVE 16
20 Metal Energy MEE 16
";
    let stats = random_play(fighting, metal, [0x07EB_1F16, 0x5B1C], 24, 7);
    assert!(stats.attacks > 50 && stats.trainers > 50, "{stats:?}");
}

#[test]
fn latias_chikorita_applin_box_admits_and_heros_cape_counts_as_an_ace_spec() {
    let list = "\
Pokémon: 12
4 Latias ex SSP 76
4 Chikorita MEG 8
2 Applin TWM 17
2 Applin TWM 126

Trainer: 29
4 Area Zero Underdepths SCR 131
4 Forest of Vitality MEG 117
4 Energy Switch MEG 115
4 Switch MEG 130
4 Energy Retrieval SVI 171
4 Adventure Lantern DLR 90
1 Hero's Cape TEF 152
4 Cyrano SSP 170

Energy: 19
7 Grass Energy MEE 9
6 Water Energy MEE 11
6 Lightning Energy MEE 12
Total Cards: 60
";
    let ids =
        crate::worlds_2026::resolved_deck_def_ids(&parse_and_validate_standard_deck(list).unwrap());
    admit(&ids, &ids);
    for two_aces in [
        "4 Chikorita MEG 8\n2 Hero's Cape TEF 152\n54 Grass Energy MEE 9\n",
        "4 Chikorita MEG 8\n1 Hero's Cape TEF 152\n1 Unfair Stamp TWM 165\n54 Grass Energy MEE 9\n",
    ] {
        assert_eq!(
            parse_and_validate_standard_deck(two_aces),
            Err(crate::DecklistError::TooManyAceSpecs { count: 2 })
        );
    }
}

#[test]
fn audino_azurill_canari_reprints_import_under_one_name_limit() {
    let deck = parse_and_validate_standard_deck(
        "2 Mega Audino ex ASC 172\n1 Mega Audino ex ASC 253\n2 Azurill DLR 80\n1 Azurill DLR 115\n\
         2 Canari ASC 185\n1 Canari ASC 257\n1 Canari ASC 291\n50 Psychic Energy MEE 13",
    )
    .unwrap();
    let deck = crate::worlds_2026::resolved_deck_def_ids(&deck);
    assert_eq!(deck.len(), 60);
    for (name, copies) in [("Mega Audino ex", 3), ("Azurill", 3), ("Canari", 4)] {
        assert_eq!(deck.iter().filter(|&&d| d == id(name)).count(), copies);
    }
    admit(&deck, &deck);
}

#[test]
fn meganium_hydrapple_box_aliases_import_as_their_canonical_printings() {
    let deck = parse_and_validate_standard_deck(
        "1 Meganium MEP 1\n1 Applin PRE 9\n1 Dipplin PRE 10\n1 Dipplin TWM 170\n\
         1 Hydrapple ex PRE 11\n1 Hydrapple ex SCR 156\n1 Hydrapple ex SCR 167\n\
         1 Bug Catching Set PRE 102\n1 Briar PRE 100\n1 Briar SCR 163\n1 Briar SCR 171\n\
         1 Tapu Bulu SFA 65\n48 Grass Energy MEE 9",
    )
    .unwrap();
    let ids = crate::worlds_2026::resolved_deck_def_ids(&deck);
    for (canonical, copies) in [
        (pid("MEG", "10"), 1),
        (pid("SCR", "12"), 1),
        (pid("TWM", "18"), 2),
        (pid("SCR", "14"), 3),
        (pid("TWM", "143"), 1),
        (pid("SCR", "132"), 3),
        (pid("SFA", "6"), 1),
    ] {
        assert_eq!(ids.iter().filter(|&&d| d == canonical).count(), copies);
    }
    admit(&ids, &ids);
}

#[test]
fn metal_rocket_fighting_aliases_import_as_their_canonical_printings() {
    let deck = parse_and_validate_standard_deck(
        "1 Okidogi SFA 74\n1 Okidogi PRE 57\n1 Okidogi TWM 111\n1 Honedge POR 56\n\
         1 Doublade MEP 67\n1 Doublade POR 98\n1 Duraludon SCR 106\n\
         1 Archaludon ex SSP 224\n1 Archaludon ex SSP 241\n51 Metal Energy MEE 8",
    )
    .unwrap();
    let ids = crate::worlds_2026::resolved_deck_def_ids(&deck);
    for (canonical, copies) in [
        (pid("TWM", "111"), 3),
        (pid("POR", "57"), 2),
        (pid("SSP", "130"), 2),
    ] {
        assert_eq!(ids.iter().filter(|&&d| d == canonical).count(), copies);
    }
    admit(&ids, &ids);
}

#[test]
fn rayquaza_zoroark_aliases_import_and_split_cards_share_one_name_limit() {
    let deck = parse_and_validate_standard_deck(
        "1 Mega Rayquaza ex DLR 84\n1 Mega Rayquaza ex DLR 138\n1 Mega Rayquaza ex DLR 141\n\
         1 Blowtorch PFL 117\n1 N's Zorua JTG 97\n1 N's Zoroark ex JTG 175\n1 N's Zoroark ex JTG 185\n\
         1 N's Zoroark ex JTG 189\n1 Custom Vest DLR 127\n51 Fire Energy MEE 2",
    )
    .unwrap();
    let ids = crate::worlds_2026::resolved_deck_def_ids(&deck);
    for (canonical, copies) in [
        (pid("DLR", "84"), 3),
        (pid("PFL", "86"), 1),
        (pid("JTG", "98"), 3),
        (pid("DLR", "91"), 1),
    ] {
        assert_eq!(ids.iter().filter(|&&d| d == canonical).count(), copies);
    }
    admit(&ids, &ids);
    assert_eq!(pid("ASC", "137"), pid("JTG", "98"));
    assert_eq!(pid("ASC", "286"), pid("JTG", "98"));
    for (list, name) in [
        (
            "1 Mega Rayquaza ex DLR 84\n2 Legendary Pyroduct DLR 94\n3 Legendary Pyroduct DLR 95\n54 Fire Energy MEE 2",
            "Legendary Pyroduct",
        ),
        (
            "3 Chi-Yu PBL 59\n2 Chi-Yu TWM 39\n55 Fire Energy MEE 2",
            "Chi-Yu",
        ),
    ] {
        assert_eq!(
            parse_and_validate_standard_deck(list),
            Err(crate::DecklistError::TooManyCopies {
                card_name: name.into(),
                count: 5
            })
        );
    }
}

#[test]
fn surfer_morty_great_haul_net_aliases_import_as_their_canonical_printings() {
    let deck = parse_and_validate_standard_deck(
        "4 Rellor TEF 23\n1 Surfer SSP 187\n1 Surfer SSP 235\n1 Surfer ASC 200\n1 Surfer ASC 293\n\
         1 Morty's Conviction TEF 155\n1 Morty's Conviction TEF 201\n1 Morty's Conviction TEF 211\n\
         1 Great Haul Net CRI 78\n48 Grass Energy MEE 9",
    )
    .unwrap();
    let deck = crate::worlds_2026::resolved_deck_def_ids(&deck);
    assert!(deck[4..8].iter().all(|&d| d == id("Surfer")));
    assert!(deck[8..11].iter().all(|&d| d == id("Morty's Conviction")));
    assert_eq!(deck[11], id("Great Haul Net"));
    admit(&deck, &deck);
}

#[test]
fn trainer_reprints_import_as_canonical_printings_and_two_ace_specs_are_rejected() {
    let deck = parse_and_validate_standard_deck(
        "4 Rellor TEF 23\n\
         1 Lisia's Appeal SSP 179\n1 Lisia's Appeal SSP 234\n1 Lisia's Appeal SSP 246\n\
         1 Ruffian JTG 157\n1 Ruffian JTG 181\n\
         1 Punk Helmet PFL 92\n1 Punk Helmet PFL 121\n\
         1 Larry's Skill PRE 115\n1 Larry's Skill PRE 139\n\
         1 Rescue Board TEF 159\n1 Rescue Board TWM 225\n1 Rescue Board PRE 126\n\
         1 Scoop Up Cyclone PRE 128\n\
         1 Accompanying Flute TWM 142\n\
         1 N's Plan BLK 83\n1 N's Plan BLK 163\n1 N's Plan BLK 170\n\
         1 Salvatore TEF 160\n1 Salvatore TEF 202\n1 Salvatore TEF 212\n\
         36 Grass Energy MEE 9",
    )
    .unwrap();
    let deck = crate::worlds_2026::resolved_deck_def_ids(&deck);
    for (range, name) in [
        (4..7, "Lisia's Appeal"),
        (7..9, "Ruffian"),
        (9..11, "Punk Helmet"),
        (11..13, "Larry's Skill"),
        (13..16, "Rescue Board"),
        (16..17, "Scoop Up Cyclone"),
        (17..18, "Accompanying Flute"),
        (18..21, "N's Plan"),
        (21..24, "Salvatore"),
    ] {
        assert!(deck[range].iter().all(|&d| d == id(name)), "{name}");
    }
    admit(&deck, &deck);
    assert_eq!(pid("PRE", "129"), id("Sparkling Crystal"));
    assert_eq!(
        parse_and_validate_standard_deck(
            "4 Rellor TEF 23\n1 Scoop Up Cyclone TWM 162\n1 Sparkling Crystal SCR 142\n54 Grass Energy MEE 9"
        ),
        Err(crate::DecklistError::TooManyAceSpecs { count: 2 })
    );
}

#[test]
fn grand_tree_counts_as_an_ace_spec() {
    assert_eq!(
        parse_and_validate_standard_deck(
            "1 Grand Tree SCR 136\n1 Secret Box TWM 163\n4 Grookey TWM 14\n54 Grass Energy MEE 9"
        ),
        Err(crate::DecklistError::TooManyAceSpecs { count: 2 })
    );
}

#[test]
fn special_energy_and_tool_reprints_import_and_maximum_belt_is_an_ace_spec() {
    let deck = parse_and_validate_standard_deck(
        "4 Snorunt ASC 46\n2 Froslass TWM 53\n1 Froslass TWM 174\n1 Froslass SVP 117\n\
         2 Bubbly Water Energy CRI 84\n2 Bubbly Water Energy DLR 132\n\
         2 Prism Energy ASC 216\n2 Prism Energy BLK 86\n4 Boomerang Energy TWM 166\n\
         1 Counter Gain SSP 169\n1 Counter Gain SSP 249\n1 Counter Gain ASC 186\n1 Counter Gain ASC 259\n\
         2 Brave Bangle WHT 80\n2 Brave Bangle PBL 104\n1 Maximum Belt PRE 117\n\
         4 Voltaic Lightning Energy PBL 84\n4 Magnetic Metal Energy CRI 85\n\
         4 Shadowy Darkness Energy PBL 83\n19 Water Energy SVE 3",
    )
    .unwrap();
    let deck = crate::worlds_2026::resolved_deck_def_ids(&deck);
    for (range, name) in [
        (4..8, "Froslass"),
        (8..12, "Bubbly Water Energy"),
        (12..16, "Prism Energy"),
        (20..24, "Counter Gain"),
        (24..28, "Brave Bangle"),
        (28..29, "Maximum Belt"),
    ] {
        assert!(deck[range].iter().all(|&d| d == id(name)), "{name}");
    }
    admit(&deck, &deck);
    let with = |tools: &str| {
        parse_and_validate_standard_deck(&format!(
            "4 Snorunt ASC 46\n{tools}\n54 Water Energy SVE 3"
        ))
    };
    assert!(with("1 Maximum Belt TEF 154\n1 Brave Bangle WHT 80").is_ok());
    assert_eq!(
        with("1 Maximum Belt TEF 154\n1 Maximum Belt PRE 117"),
        Err(crate::DecklistError::TooManyAceSpecs { count: 2 })
    );
}

#[test]
fn tyme_rotom_acerola_reprints_import_and_amulet_of_hope_is_an_ace_spec() {
    let deck = parse_and_validate_standard_deck(
        "1 Fan Rotom SCR 118\n1 Fan Rotom PRE 85\n1 Fan Rotom ASC 171\n1 Fan Rotom ASC 250\n\
         2 Tyme SSP 190\n2 Tyme PRE 143\n1 Acerola's Mischief MEG 113\n1 Acerola's Mischief MEG 165\n\
         1 Acerola's Mischief MEG 183\n1 Acerola's Mischief ASC 180\n1 Amulet of Hope SSP 162\n\
         1 Lively Stadium SSP 180\n1 Hand Trimmer TEF 150\n1 Community Center TWM 146\n\
         1 Mystery Garden MEG 122\n1 Mystery Garden MEG 172\n42 Psychic Energy SVE 5",
    )
    .unwrap();
    let ids = crate::worlds_2026::resolved_deck_def_ids(&deck);
    for (name, copies) in [
        ("Fan Rotom", 4),
        ("Tyme", 4),
        ("Acerola's Mischief", 4),
        ("Mystery Garden", 2),
    ] {
        assert_eq!(
            ids.iter().filter(|&&d| d == id(name)).count(),
            copies,
            "{name}"
        );
    }
    admit(&ids, &ids);
    let base = "4 Fan Rotom SCR 118\n1 Amulet of Hope SSP 162\n";
    assert!(parse_and_validate_standard_deck(&format!("{base}55 Psychic Energy SVE 5")).is_ok());
    assert_eq!(
        parse_and_validate_standard_deck(&format!(
            "{base}1 Grand Tree SCR 136\n54 Psychic Energy SVE 5"
        )),
        Err(crate::DecklistError::TooManyAceSpecs { count: 2 })
    );
}

#[test]
fn trainer_tech_reprints_import_and_headset_and_blender_are_ace_specs() {
    let deck = parse_and_validate_standard_deck(
        "2 Rellor TEF 23\n1 Pokémon Catcher POR 82\n1 Pokémon Catcher SVI 187\n1 Hassel TWM 205\n\
         1 Lucian TWM 208\n1 Mega Signal ASC 193\n1 Mega Signal MEG 171\n1 Miracle Headset SSP 183\n\
         51 Grass Energy MEE 9",
    )
    .unwrap();
    let deck = crate::worlds_2026::resolved_deck_def_ids(&deck);
    let expected = [
        "Pokémon Catcher",
        "Pokémon Catcher",
        "Hassel",
        "Lucian",
        "Mega Signal",
        "Mega Signal",
    ]
    .map(id);
    assert_eq!(deck[2..8], expected);
    admit(&deck, &deck);
    assert_eq!(
        parse_and_validate_standard_deck(
            "4 Rellor TEF 23\n1 Miracle Headset SSP 183\n1 Brilliant Blender SSP 164\n54 Grass Energy MEE 9"
        ),
        Err(crate::DecklistError::TooManyAceSpecs { count: 2 })
    );
}

#[test]
fn zoroark_sharpedo_box_reprints_import_and_share_name_limits() {
    let deck = parse_and_validate_standard_deck(
        "1 N's Reshiram JTG 116\n1 Binding Mochi PRE 95\n1 Binding Mochi SFA 55\n1 Toxel PFL 67\n56 Darkness Energy MEE 15",
    )
    .unwrap();
    let deck = crate::worlds_2026::resolved_deck_def_ids(&deck);
    assert_eq!(
        deck[..4],
        ["N's Reshiram", "Binding Mochi", "Binding Mochi", "Toxel"].map(id)
    );
    admit(&deck, &deck);
    assert_eq!(
        parse_and_validate_standard_deck(
            "1 Toxel PFL 67\n3 Binding Mochi PRE 95\n2 Binding Mochi SFA 55\n54 Darkness Energy MEE 15"
        ),
        Err(crate::DecklistError::TooManyCopies {
            card_name: "Binding Mochi".into(),
            count: 5
        })
    );
    assert_eq!(pid("SFA", "61"), id("Night Stretcher"));
    for (name, printings) in [
        ("N's PP Up", &["JTG 153", "ASC 195", "ASC 262"][..]),
        (
            "Pecharunt ex",
            &["SFA 39", "SFA 85", "SFA 93", "SFA 95", "PRE 163"],
        ),
        (
            "Tool Scrapper",
            &[
                "ASC 212", "DRX 116", "RCL 168", "RCL 208", "WHT 85", "CRI 115",
            ],
        ),
        ("Carvanha", &["PFL 60"]),
        ("Mega Sharpedo ex", &["PFL 61", "PFL 113", "PFL 127"]),
        ("Tatsugiri", &["TWM 131", "TWM 186", "SVP 118"]),
    ] {
        for printing in printings {
            let deck = parse_and_validate_standard_deck(&format!(
                "1 Carvanha PFL 60\n1 {name} {printing}\n58 Darkness Energy MEE 15"
            ))
            .unwrap();
            let expected = if name == "Carvanha" {
                pid("PFL", "60")
            } else {
                id(name)
            };
            assert_eq!(
                crate::worlds_2026::resolved_deck_def_ids(&deck)[1],
                expected,
                "{printing}"
            );
        }
    }
    assert_ne!(
        resolve_printing(&PrintingId::new("BLK", "85")),
        Some(id("Tool Scrapper").0 as usize)
    );
}

#[test]
fn talonflame_kangaskhan_hariyama_decklists_enforce_limits_and_survive_random_play() {
    assert_eq!(
        parse_and_validate_standard_deck(
            "3 Riolu MEG 76\n2 Riolu PRE 50\n55 Basic {F} Energy MEE 14"
        ),
        Err(crate::DecklistError::TooManyCopies {
            card_name: "Riolu".into(),
            count: 5
        })
    );
    assert_eq!(
        parse_and_validate_standard_deck(
            "4 Riolu PRE 50\n1 Secret Box TWM 163\n1 Unfair Stamp TWM 165\n54 Basic {F} Energy MEE 14"
        ),
        Err(crate::DecklistError::TooManyAceSpecs { count: 2 })
    );
    let talonflame = "\
Pokémon: 14
4 Mega Kangaskhan ex MEG 164
3 Talonflame ex DLR 124
2 Bloodmoon Ursaluna ex PRE 168
2 Riolu PRE 50
2 Riolu MEG 76
1 Mega Lucario ex MEG 77
Trainer: 19
4 Ciphermaniac's Codebreaking PRE 104
4 Dusk Ball SSP 175
1 Secret Box TWM 163
4 Switch MEG 130
3 Air Balloon ASC 181
3 Gravity Mountain SSP 177
Energy: 27
4 Ignition Energy PFL 124
23 Basic {F} Energy SVE 14
";
    let hariyama = "\
Pokémon: 16
4 Makuhita MEP 68
4 Hariyama MEG 73
4 Bloodmoon Ursaluna ex SVP 177
4 Mega Kangaskhan ex MEP 25
Trainer: 14
4 Ciphermaniac's Codebreaking TEF 198
4 Dusk Ball SSP 175
4 Switch MEG 130
2 Boss's Orders MEG 114
Energy: 30
4 Ignition Energy WHT 86
26 Basic {F} Energy MEE 14
";
    let stats = random_play(talonflame, hariyama, [0x2B_025B, 0x2B5E], 20, 9);
    assert!(stats.checks >= 100, "{stats:?}");
}

#[test]
fn ethan_thorns_and_solrock_hooh_reprints_resolve_and_survive_random_play() {
    for (alias, canonical) in [
        ("DLR 124", "DLR 88"),
        ("TWM 202", "TWM 141"),
        ("TWM 216", "TWM 141"),
        ("TWM 222", "TWM 141"),
        ("SVP 177", "TWM 141"),
        ("PRE 168", "TWM 141"),
        ("MEG 164", "MEG 104"),
        ("MEG 182", "MEG 104"),
        ("MEP 25", "MEG 104"),
        ("MEP 68", "MEG 72"),
        ("TEF 198", "TEF 145"),
        ("PRE 104", "TEF 145"),
        ("PFL 124", "WHT 86"),
        ("DRI 209", "DRI 39"),
        ("DRI 230", "DRI 39"),
        ("DRI 239", "DRI 39"),
        ("ASC 26", "DRI 39"),
        ("TWM 196", "TWM 77"),
        ("PRE 32", "TWM 77"),
        ("ASC 106", "MEG 75"),
        ("DRI 221", "DRI 165"),
        ("DRI 236", "DRI 165"),
        ("MEG 176", "MEG 132"),
        ("MEG 186", "MEG 132"),
    ] {
        assert_eq!(printed(alias).0, printed(canonical).0, "{alias}");
    }
    let ethan_thorns = "\
Pokémon: 14
2 Ethan's Ho-Oh ex DRI 39
1 Ethan's Ho-Oh ex DRI 209
1 Ethan's Ho-Oh ex ASC 26
2 Iron Thorns ex TWM 77
1 Iron Thorns ex TWM 196
1 Iron Thorns ex PRE 32
3 Mega Kangaskhan ex MEG 104
3 Lunatone MEG 74
Trainer: 18
2 Ethan's Adventure DRI 165
1 Ethan's Adventure DRI 221
1 Ethan's Adventure DRI 236
2 Wally's Compassion MEG 132
1 Wally's Compassion MEG 176
1 Wally's Compassion MEG 186
4 Switch MEG 130
3 Boss's Orders MEG 114
3 Ciphermaniac's Codebreaking TEF 145
Energy: 28
14 Basic {R} Energy SVE 10
14 Basic {L} Energy SVE 12
";
    let solrock_hooh = "\
Pokémon: 16
2 Solrock MEG 75
2 Solrock ASC 106
4 Lunatone ASC 105
2 Ethan's Ho-Oh ex DRI 230
2 Ethan's Ho-Oh ex DRI 239
4 Mega Kangaskhan ex MEG 182
Trainer: 14
4 Wally's Compassion MEG 132
4 Ethan's Adventure DRI 165
4 Switch MEG 130
2 Boss's Orders MEG 114
Energy: 30
4 Rocky Fighting Energy POR 87
14 Basic {F} Energy MEE 14
12 Basic {R} Energy SVE 10
";
    let stats = random_play(ethan_thorns, solrock_hooh, [0x2B_002B, 0x2B2B], 20, 9);
    assert!(stats.checks >= 100, "{stats:?}");
}
