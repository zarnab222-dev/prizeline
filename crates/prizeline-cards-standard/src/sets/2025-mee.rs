//! `MEE` — Mega Evolution Basic Energy: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::CardDraft;

define_set! {
    "MEE";

    "9" basic_energy("Grass Energy", Grass)
        .draft("Basic Grass Energy"),
        reprints [("MEE", "1"), ("SVE", "1"), ("SVE", "9")]
    => CardDraft::default();

    "10" basic_energy("Fire Energy", Fire)
        .draft("Basic Fire Energy")
    => CardDraft::default();

    "11" basic_energy("Water Energy", Water)
        .draft("Basic Water Energy"),
        reprints [("MEE", "3"), ("SVE", "3"), ("SVE", "11")]
    => CardDraft::default();

    "12" basic_energy("Lightning Energy", Lightning)
        .draft("Basic Lightning Energy"),
        reprints [("MEE", "4"), ("SVE", "4"), ("SVE", "12")]
    => CardDraft::default();

    "13" basic_energy("Psychic Energy", Psychic)
        .draft("Basic Psychic Energy")
    => CardDraft::default();

    "14" basic_energy("Fighting Energy", Fighting)
        .draft("Basic Fighting Energy"),
        reprints [("MEE", "6"), ("SVE", "6"), ("SVE", "14"), ("SVE", "22")]
    => CardDraft::default();

    "15" basic_energy("Darkness Energy", Darkness)
        .draft("Basic Darkness Energy")
    => CardDraft::default();

    "16" basic_energy("Metal Energy", Metal)
        .draft("Basic Metal Energy"),
        reprints [("MEE", "8"), ("SVE", "8"), ("SVE", "16"), ("SVE", "24")]
    => CardDraft::default();
}

