# using prizeline from a training loop

the [linked C11 consumer](../crates/prizeline-ffi/tests/consumer.c) runs without checkpoints or a GPU. it exercises a scaled v1 pool and search handle, recovery from an undersized buffer, and separate v2 and ticketed calls. run it from the repository root on Linux with the default Cargo target directory.

```sh
cargo build -p prizeline-ffi
cc -std=c11 -Wall -Wextra -Werror -Iinclude crates/prizeline-ffi/tests/consumer.c \
  -Ltarget/debug -lprizeline_ffi -o target/consumer
LD_LIBRARY_PATH=target/debug target/consumer
```

## choose the trajectory contract

`prizeline_abi_version()` identifies the [C interface](../include/prizeline.h). `prizeline_simulation_version()` gives the highest supported simulation version. **inspect the handles to find the version in use.** ABI 2 supports both v1 and v2.

| goal | pool and search constructors | what changes |
|---|---|---|
| continue a v1 experiment | keep the original artifacts and `*_create` or `*_create_scaled` | both select `PRIZELINE_LEGACY`. pass one scale per field when using scales |
| compare builds on v1 inputs | same constructors, new process and output directory per build | keep the card map, schema, scales, masking, learner and frozen opponents fixed |
| isolate the search clock | v1 pool, `prizeline_search_create_versioned` with `PRIZELINE_SEARCH_LEGACY_EPISODE_CLOCK` | report the episode decision index while preserving legacy mask draws. schemas without `ReadoutDecisionIndex` see the change only in metadata |
| train with revised rules and features | both `*_create_versioned` with `PRIZELINE_V2` | Items and Supporters resolve before entering discard. printed Ability flags, standalone critic printing IDs and the search clock can change |

the current v2 build also corrects three rules. when a hand copy becomes public through Rare Candy, Tyme or Doublade, an indistinguishable hidden copy can still be in Prizes. Briar checks the Pokémon using the attack, even for a copied attack. Transformation Tome carries forward which Abilities were used, including across a switch and a swap back.

v1 keeps the previous behavior and replay fingerprint. v2 keeps its ABI selector but has a new replay fingerprint. replay earlier v2 logs with their original library. in Rust, `SimulationVersion::V2.configure(spec)` and the existing `with_deferred_trainer_discard()` opt into the full v2 rules.

for a mid-turn search after a replacement, fork the pool slot with `prizeline_search_fork_vec_slot`. a Rust snapshot can also carry `active_effects_view()` in `SettledMainSnapshot.effects`. the C live snapshot carries the current Ability mask only and cannot restore a displaced Ability's history.

on ABI 2, record `prizeline_pool_info` and `prizeline_search_info` with the run. check the simulation versions, search mode, adapter, mask configuration and effective catalog, schema and vocabulary fingerprints. fingerprints compare handles within one build. hash the library and input files separately. use the same pins in evaluation, including any intentional difference between actor and search masking.

## verify a frozen bundle

[53be285-v1.sha256](53be285-v1.sha256) identifies the archived x86-64 libraries and external inputs used for [v1 verification](BENCHMARKS.md#paired-l4-training). only checksums ship here. the catalog supports the printing audit. the learner loads its platform library, card map and schema descriptor. a local rebuild can have a different digest. record it under a new identifier.

to check the complete five-file set before loading either library, set `BUNDLE` to the unpacked directory. from the repository root on Linux, run

```sh
pins="$PWD/docs/53be285-v1.sha256"
(cd "${BUNDLE:?set BUNDLE to the unpacked directory}" && sha256sum --strict -c "$pins")
```

in PowerShell, run

```powershell
$pins = Get-Content -LiteralPath docs/53be285-v1.sha256 -ErrorAction Stop
if ($pins.Count -ne 5) { throw 'incomplete checksum list' }
foreach ($line in $pins) {
    $digest, $name = $line -split '  ', 2
    $file = Join-Path $env:BUNDLE $name -ErrorAction Stop
    if ((Get-FileHash -LiteralPath $file -Algorithm SHA256 -ErrorAction Stop).Hash -ne $digest) {
        throw "SHA-256 mismatch for $name"
    }
}
```

keep a frozen map even if a newer registry resolves more aliases. check every imported deck and distinguish the physical printing's `int32_t` external ID from the canonical `uint16_t` definition. in v1, encoded critic bags can include printing IDs while `prizeline_pool_priv_bags` uses definition-based IDs. v2 aligns the two. keep critic bags and spectator snapshots out of the actor.

## deliver one decision per live slot

- **ordinary delivery.** one group uses signed ID `-1` for synchronous calls. two groups can use `prizeline_pool_step_and_encode_async_submit` and `prizeline_pool_step_and_encode_async_wait` with IDs `0` and `1`. keep disjoint outputs live until each wait consumes its submission. an invalid count pointer can leave the submission pending. records and actions use local slot order. the zero-based record column `7` gives the packed row, or `-1` for an inactive slot. `active_slots_ptr` and refill IDs use global slots. apply the actor mask once.
- **ticketed delivery.** configure frozen policies before the first batch. submit actions for real rows in packed order. pad and mask extra device rows yourself. each ticket admits one step and one release. wait for the final reader, including any device copy, before releasing its buffer. a reset cannot complete a transfer.
- **recovery.** when a step-and-encode wait returns `PRIZELINE_ERR_BUFFER_TOO_SMALL`, the step and finished games have committed. retain those finishes, grow to `req_cap` and retry only `prizeline_pool_encode_sync` or `prizeline_pool_batch_encode` as applicable. on a worker panic discard the affected rollout and reset every slot of that group before reuse.
- **cohort accounting.** drain both groups when measuring complete episodes. report retained decisions, simulated actions, completions, censors and unfinished games separately. a matching decision count alone can hide different work.
