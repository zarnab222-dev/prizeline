//! `MEE` — Mega Evolution Basic Energy: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::CardDraft;

define_set! {
    "MEE";

    "9" basic_energy("Grass Energy", Grass)
        .verified_src("https://limitlesstcg.com/cards/MEE/9; official-rulebook-2026-02", "Basic Grass Energy: one Grass unit, no other text; exempt from the four-copy limit."),
        reprints [("MEE", "1"), ("SVE", "1"), ("SVE", "9")]
    => CardDraft::default();

    "10" basic_energy("Fire Energy", Fire)
        .verified_src("https://limitlesstcg.com/cards/MEE/10; official-rulebook-2026-02", "Basic Fire Energy: one Fire unit, no other text; exempt from the four-copy limit.")
    => CardDraft::default();

    "11" basic_energy("Water Energy", Water)
        .verified_src("https://limitlesstcg.com/cards/MEE/11; official-rulebook-2026-02", "Basic Water Energy: one Water unit, no other text; exempt from the four-copy limit."),
        reprints [("MEE", "3"), ("SVE", "3"), ("SVE", "11")]
    => CardDraft::default();

    "12" basic_energy("Lightning Energy", Lightning)
        .verified_src("https://limitlesstcg.com/cards/MEE/12; official-rulebook-2026-02", "Basic Lightning Energy: one Lightning unit, no other text; exempt from the four-copy limit."),
        reprints [("MEE", "4"), ("SVE", "4"), ("SVE", "12")]
    => CardDraft::default();

    "13" basic_energy("Psychic Energy", Psychic)
        .verified_src("https://limitlesstcg.com/cards/MEE/13; official-rulebook-2026-02", "Basic Psychic Energy: one Psychic unit, no other text; exempt from the four-copy limit.")
    => CardDraft::default();

    "14" basic_energy("Fighting Energy", Fighting)
        .verified_src("https://limitlesstcg.com/cards/MEE/14; official-rulebook-2026-02", "Basic Fighting Energy: one Fighting unit, no other text; exempt from the four-copy limit."),
        reprints [("MEE", "6"), ("SVE", "6"), ("SVE", "14"), ("SVE", "22")]
    => CardDraft::default();

    "15" basic_energy("Darkness Energy", Darkness)
        .verified_src("https://limitlesstcg.com/cards/MEE/15; official-rulebook-2026-02", "Basic Darkness Energy: one Darkness unit, no other text; exempt from the four-copy limit."),
        reprints [("SFA", "98")]
    => CardDraft::default();

    "16" basic_energy("Metal Energy", Metal)
        .verified_src("https://limitlesstcg.com/cards/MEE/16; official-rulebook-2026-02", "Basic Metal Energy: one Metal unit, no other text; exempt from the four-copy limit."),
        reprints [("MEE", "8"), ("SVE", "8"), ("SVE", "16"), ("SVE", "24"), ("SFA", "99")]
    => CardDraft::default();
}
