//! Card behavior tests grouped by deck archetype. A card's definition lives in
//! `sets/<set>.rs`; these suites exercise interactions across printings and sets.

mod arboliva_okidogi_lopunny_gengar;
mod archaludon_mamoswine_doublade_cinccino;
mod azumarill_slaking_slowking;
mod basic_box_bolt;
mod basic_box_dhelmise;
mod beedrill_grimmsnarl_support;
mod bellibolt_dragonite_hydreigon_abomasnow;
mod chandelure_noctowl_eevee_trainers;
mod charizard_ceruledge_yanmega;
mod colorless_water_tail;
mod crustle_water_festival;
mod dark_psychic_techs;
mod decidueye_palafin_eelektross_sinistcha;
mod dragapult_alakazam;
mod dusknoir_psychic_techs;
mod eevee_box_and_megas;
mod ethan_cynthia_core;
mod excadrill_metal_techs;
mod fighting_rock_mega;
mod ghost_fire_psychic;
mod grass_megas_and_sinistcha;
mod grass_tera_box;
mod hop_iono_lightning;
mod lightning_water_dragon;
mod mega_and_misc_techs;
mod meganium_hydrapple_grass;
mod metal_rocket_and_fighting;
mod misc_basics_and_evos;
mod rayquaza_zoroark_dark;
mod remaining_trainers;
mod remaining_trainers_tools_stadiums;
mod rocket_and_festival_m7b;
mod rocket_core;
mod special_energy_and_checkup_m7b;
mod tail_trainers_and_tyme;
mod talonflame_rayquaza_fighting;
mod top_trainers_and_stadiums;
mod trainers_and_techs;
mod zoroark_sharpedo_dark;

use crate::{PrintingId, StandardCardEntry, lookup_card};

/// Registry entries for `printings`, in the given order.
fn suite_entries(printings: &[(&str, &str)]) -> Vec<StandardCardEntry> {
    printings
        .iter()
        .map(|&(set, number)| {
            lookup_card(&PrintingId::new(set, number))
                .unwrap_or_else(|| panic!("unregistered printing {set} {number}"))
                .clone()
        })
        .collect()
}
