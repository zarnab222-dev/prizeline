# contributing to prizeline

thanks for looking. prizeline is pre-release and built in public, so the most useful contributions right now are small and checkable: one card, one rules bug with a reproduction, one benchmark with its pins.

this guide covers:

- [three rules that do not bend](#three-rules-that-do-not-bend)
- [setup](#setup)
- [authoring a Standard card](#authoring-a-standard-card), step by step
- [engine, dsl, runtime, and ffi changes](#engine-dsl-runtime-and-ffi-changes)
- [reporting a benchmark](#reporting-a-benchmark)
- [pull-request checklist](#pull-request-checklist)

by participating you agree to the [code of conduct](CODE_OF_CONDUCT.md).

## three rules that do not bend

**1. provenance.** every rule, timing window, and card effect is written independently from public sources: the official rulebook and tournament rules, official rulings, the printed card, and observable public tournament play. never bring in:

- decompiled or reverse-engineered code, schemas, or enum numbering from any proprietary game client;
- source code from any other simulator, whatever its license;
- card scans, artwork, logos, or card text copied word for word;
- proprietary binaries, model weights, or private datasets.

write from the public sources, not from memory of another implementation; if you cannot keep the two apart for a particular card or mechanic, pick a different one. if you use an AI coding assistant, the same rule applies to what you put in its context. [docs/PROVENANCE.md](docs/PROVENANCE.md) is the full contract, including the project author's own disclosure.

**2. correctness before speed.** conservation, noninterference, reference-oracle, and canary tests are never weakened, skipped, or marked ignored to make a change pass or a number look better. an optimization stays only if it clears its pre-registered gate in [docs/BENCHMARKS.md](docs/BENCHMARKS.md); otherwise it is reverted.

**3. honest numbers.** say whether a number is a measurement, a prediction, or a simulation. a measurement comes with the CPU, OS, toolchain, commit, seed, and exact command, so someone else can check it.

## setup

you need a stable rust toolchain; the project is developed on `rustc 1.100.1` and older toolchains are untested. there are no other dependencies: the workspace uses only the standard library.

```sh
git clone https://github.com/zarnab222-dev/prizeline
cd prizeline
cargo test --workspace
```

the commands you will use most:

| command | what it checks |
|---|---|
| `cargo test --workspace` | everything: rules, conservation, noninterference, canaries, puzzles, ip firewall |
| `cargo test -p prizeline-cards-standard` | the card registry, both pinned decklists end to end, and the ip firewall |
| `cargo test -p prizeline-cards-standard --test ip_firewall` | only the ip firewall (6 tests) |
| `cargo clippy --workspace --all-targets` | lints; the tree is at zero warnings, please keep it there |
| `cargo run --release -p prizeline-cli -- soak --games 20000 --threads 4` | random legal play across the whole Standard pool with conservation and noninterference checks; finishes in seconds once built |
| `cargo +nightly miri test -p prizeline-ffi --lib` | undefined-behavior check for the C ABI; needed only if you touch `prizeline-ffi` |

there is no CI yet. you run these checks before opening a pull request, and the maintainer runs them again before merging.

on formatting: match the code around your change. the tree is not yet `rustfmt`-clean, so please do not run `cargo fmt --all` in a feature branch; it would bury your change in unrelated diffs.

## authoring a Standard card

all card work happens in [`crates/prizeline-cards-standard`](crates/prizeline-cards-standard). it is the only crate allowed to contain real card names, and a test fails if a registered name (other than the deliberate Basic Energy and `Switch` exemptions) leaks into the rust sources of any other crate.

a card is three things: a **registry entry** (identity, stats, citation), an **effect** (a small verified program per attack, ability, or trainer effect), and a **test**. cards are grouped into shard files under `src/`. the examples below follow the [`tier2d` shard](crates/prizeline-cards-standard/src/tier2d_zoroark_sharpedo_dark.rs), which is the best model to copy from. shards differ in small ways (helper names, import aliases, the exact citation format their tests assert), so when you add to an existing shard, match that shard.

### 0. pick a card and say so

- run `cargo run -p prizeline-cli -- export-catalog` to see every printing already registered. (basic energy also imports by name from any set, so those printings are not all listed.)
- open or comment on a [card request](https://github.com/zarnab222-dev/prizeline/issues/new?template=card_request.yml) so two people do not author the same card.
- start with a card whose mechanics already exist. skim the public methods of `ProgramBuilder` in [`crates/prizeline-dsl/src/builder.rs`](crates/prizeline-dsl/src/builder.rs): if every part of your card maps onto an existing method, it is a good first card. if it does not, see [when the builder cannot express your card](#when-the-builder-cannot-express-your-card).

### 1. gather your sources

work from the printed card. find the printing's `(set code, collector number)` as it appears in a Limitless or PTCGL decklist line, for example `ABC 123`. if the card's behavior depends on a rule or ruling (what happens with a full bench, whether a search may fail, who chooses), find the public rule or ruling that settles it and keep the link.

### 2. add the registry entry

add a `StandardCardEntry` to the end of the shard's `ENTRIES`. placeholders are in angle brackets:

```rust
StandardCardEntry {
    canonical_name: "<name exactly as printed>",
    canonical_set: "ABC",
    canonical_number: "123",
    supertype: CardSupertype::Creature,
    stage: Some(CreatureStage::Basic),
    trainer_kind: None,
    energy_kind: None,
    element: Some(ElementType::Darkness),
    hp: 70,
    prize_value: 1,
    trait_mask: 0,
    has_rule_box: false,
    is_ace_spec: false,
    is_tera: false,
    categories: &[Effect::DeckSearchAndShuffle, Effect::ActiveAttackDamage],
    provenance: verified(
        "https://limitlesstcg.com/cards/ABC/123",
        "First attack: put up to two Basics from the deck onto open Bench slots, then shuffle. \
         With a full Bench the attack ends before the search (<link to the rule or ruling>). \
         Second attack: 20.",
    ),
},
```

the citation is the part reviewers read most closely:

- **`source`** identifies the exact printing. a registry-wide test requires it to contain `SET/NUM`. in the `tier2d` shard it is the printing's public card-database URL and a shard test asserts the exact form; other shards assert slightly different forms, so check the shard's own citation test. the page is a locator for the printed card, not a source to copy from.
- **`note`** describes what the card does **in your own words**, and links the rule or ruling behind any behavior the printed card alone does not settle. do not paste card text. the text a user sees is generated from your program, not from this note.
- both fields must be non-empty, and the source must name the printing; tests enforce both.

`categories` tags the card with the reusable effect families it uses (`EffectCategory` in `prizeline-dsl`, imported as `Effect` in this shard). non-creature cards use `hp: 0`; shards define small helpers, such as `item(...)` here, that fill in the boilerplate.

### 3. write the effect

add a match arm to the shard's `author_card`, keyed by the same `(set, number)`. it returns a `CardDraft`: weakness, resistance, retreat cost, and one program per attack, ability, trainer effect, or trigger.

```rust
("ABC", "123") => CardDraft {
    weakness: Some(Fighting),
    retreat: 1,
    attacks: vec![
        // cost: one Darkness, no extra colorless. base damage 0.
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.when(Condition::HasBenchSpace(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicCreature { max_hp: None },
                    0, // minimum: a deck search may fail to find
                    2, // maximum
                    PickDest::ActorBench,
                    false, // not revealed to the opponent
                );
                b.shuffle_deck(Actor);
            });
        })?,
        // cost: one Darkness plus one colorless. plain 20 damage.
        plain_attack(EnergyCost::single(Darkness, 1, 1), 20)?,
    ],
    ..CardDraft::default()
},
```

things to know about programs:

- **the builder is the whole vocabulary.** `ProgramBuilder` has methods for drawing, searching and picking, shuffling, damage and damage counters, switching, conditions, coin flips, energy movement, healing, locks, and control flow (`when`, `unless`, `if_else`, `coin_flip`, `choose_mode_to`). helpers in [`src/author.rs`](crates/prizeline-cards-standard/src/author.rs) (`attack`, `plain_attack`, `ability`, `trigger`, `prog`, `pick`) wrap the common shapes.
- **hidden information is part of the program.** whether a pick is revealed, and who owns a choice, are arguments you pass. get them from the card and the rules, because they decide what the opponent's policy is allowed to see.
- **the verifier has the last word.** when the pool compiles, every program goes through `verify_program`. it rejects backward jumps, out-of-range pick bounds, hidden-zone reads in preconditions, unbalanced hand reveals, and private picks an opponent could not resample consistently. a rejection means the program is wrong or the card needs a primitive that does not exist yet; it is never something to work around.
- **passive effects are data.** continuous modifiers (a tool that changes retreat cost, a stadium that prevents bench damage) go in `CardDraft::passive` as a `PassiveEffect`, not in a program.

### 4. add reprints

if other printings are functionally identical, add them to the shard's `PRINTING_ALIASES` so decklists that name them import:

```rust
alias("XYZ", "45", "ABC", "123"), // (set, number) -> (canonical set, canonical number)
```

mention the equivalent printings in the canonical entry's `note`.

### 5. test it

add tests to the shard's `#[cfg(test)] mod tests`. a card is done when its tests establish four things:

1. **it imports.** a decklist line naming the printing (and each alias) resolves and passes deck validation.
2. **it compiles to the printed stats.**

   ```rust
   #[test]
   fn abc_123_compiles_to_the_printed_stats() {
       let pool = compile_standard_card_pool().unwrap();
       // look the card up by printing: a few names have more than one definition.
       let idx = resolve_printing(&PrintingId::new("ABC", "123")).unwrap();
       let def = &pool.card_defs[idx];
       assert_eq!(def.hp, 70);
       assert_eq!(def.weakness, Some(Element::Fighting));
       assert_eq!(def.retreat_cost, 1);
       assert_eq!(def.attacks[1].as_ref().unwrap().base_damage, 20);
   }
   ```

3. **it behaves like the card.** build a board, take the action, and assert the result, including the edge your ruling covers (the full bench, the failed search, the tails flip). the `Game` helper in the shard's test module builds a settled board in a few lines.
4. **state stays valid.** call `verify_invariants()` after each step; the existing helpers already do.

if the card creates an interesting tactical position, a puzzle with a proven answer in [`tests/tactical_puzzles_worlds_2026.rs`](crates/prizeline-cards-standard/tests/tactical_puzzles_worlds_2026.rs) is welcome but not required.

### 6. run the gates

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
cargo run --release -p prizeline-cli -- soak --games 20000 --threads 4
```

the soak builds decks that cover every definition in the pool, so your card is included automatically. the run must finish without an error: any conservation or noninterference failure aborts it with a message. then read three fields of the JSON line it prints. `pool_defs` should have grown by the number of definitions you added. `corpus_covered_defs` should equal `pool_defs`, meaning every definition was placed in a soak deck. `exercised_defs` counts the definitions seen in a hand, discard pile, or in play during the sampled games (one game in every `--noninterference-every`, which is `1000` by default), so a short run usually falls a little short of `pool_defs`. to check that your card really shows up, sample more often: add `--noninterference-every 50`.

### adding a new shard

if your cards do not fit an existing shard, create `src/<tier>_<theme>.rs` exporting `ENTRIES`, `PRINTING_ALIASES`, and `author_card`, declare the module in `src/lib.rs`, and append a `CardShard` to the end of `SHARDS`. definition ids are dense indices in shard order, so adding a card shifts the id of every card after it: never hard-code a numeric id, and look cards up by printing instead.

### when the builder cannot express your card

stop and open an issue describing the missing mechanic, with the rule or ruling that defines it. new mechanics are kernel work: a generic primitive in `prizeline-core`, a builder method and verifier rule in `prizeline-dsl`, and tests on the synthetic card set. two things are never acceptable:

- a card-specific special case in the engine;
- a real card name or franchise term in the code of any other crate, including comments, identifiers, and test names.

the project tracks how many new opcodes each batch of cards needs, so a card that needs none is the cheapest kind to review.

### promoting a `Draft` card

entries in the earlier shards carry `Draft` provenance: they cite their printing, but they have not been through the per-card check against the printed card that the `tier2*` shards record with tests. to promote one, re-check it against the printed card, mark its citation `Verified`, and add the tests from step 5. open an issue first, so the shard's citation format can be agreed before you touch many entries. if checking against the printed card shows the current effect is wrong, that is a rules bug: fix it in the same pull request and say so.

## engine, dsl, runtime, and ffi changes

changes to `prizeline-core`, `prizeline-dsl`, `prizeline-env`, and `prizeline-ffi` are held to a higher bar than card work, because every card and every training run sits on top of them.

- **open an issue first** for anything beyond a small fix, so the design is agreed before you build it.
- **these crates contain no real cards.** test new mechanics on the synthetic set in `prizeline-cards-micro`, where the slow reference oracle can cross-check them.
- **no silent truncation.** the state has fixed capacities; overflow is an error, never a dropped effect.
- **the information boundary is not negotiable.** anything a policy or search can observe must come from `PlayerView`. if you add an observation path, add the noninterference test and a canary that proves the test would catch a leak.
- **`unsafe` lives only in `prizeline-ffi`**, and any change there runs under Miri.
- **optimizations need a gate.** state the question, the baseline, the workload, and the keep-or-prune threshold in [docs/BENCHMARKS.md](docs/BENCHMARKS.md) before measuring, then report the result either way. a negative result with a clean protocol is a welcome contribution.
- **math and search claims are checked independently.** anything empirical or mathematical is re-derived before it merges, so show the derivation or the measurement protocol, not only the result.

a good rules-bug fix has three parts: a failing test that encodes the rule (with its citation), the fix, and a note on which cards it affects.

## reporting a benchmark

reproductions on other hardware are useful, including ones that disagree with the recorded numbers. include all of this, so the result can be compared:

```text
kind:        measurement
cpu:         <model, cores/threads>
os:          <name and version>
toolchain:   <output of `rustc --version`>
commit:      <output of `git rev-parse --short HEAD`>, clean tree
profile:     --release
command:     <the exact command line, including --seed and --threads>
output:      <the JSON line the command printed, unedited>
runs:        <how many independent launches, and the spread across them>
```

`soak` and `bench-env` each print one JSON line that includes the seed and a trace fingerprint (`trace_xor` and `trace_hash`). for `bench-env`, the trace hash tells you whether you ran the same workload as someone else; compare throughput only when it matches. `bench-undo` prints a text report and runs three serial launches by default. one launch is an anecdote: report several, and say what else was running on the machine.

## pull-request checklist

- [ ] `cargo test --workspace` passes locally.
- [ ] `cargo clippy --workspace --all-targets` reports no warnings.
- [ ] no test was weakened, skipped, or ignored.
- [ ] **cards:** every new definition has a `Verified` citation naming its printing in the shard's format, a note in my own words, and tests for import, stats, and behavior; the soak smoke run finished without errors.
- [ ] **provenance:** nothing here was derived from a proprietary client, another simulator's source, or copied card text or images.
- [ ] **names:** no real card name or franchise term appears in the code of any crate other than `prizeline-cards-standard`.
- [ ] **numbers:** every number in the description is labeled as a measurement, prediction, or simulation, and measurements carry their pins.
- [ ] **ffi only:** `cargo +nightly miri test -p prizeline-ffi --lib` passes.

keep pull requests small and single-purpose; a card or a few related cards per pull request reviews fastest. commit subjects name the area first, as the existing history does, for example `cards-standard: add ABC 123 and its reprints` or `fix(core): retreat lock timing`.

## licensing of contributions

prizeline is dual-licensed under MIT or Apache-2.0. unless you state otherwise, any contribution you intentionally submit for inclusion is licensed the same way, with no additional terms. only submit work you have the right to license.

## questions

open an issue. for anything sensitive (a vulnerability, or a concern that some content in the repository should not be public), follow [SECURITY.md](SECURITY.md) instead of filing a public issue.
