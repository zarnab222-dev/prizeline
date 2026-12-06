## what this changes

<!-- one or two sentences. link the issue it closes, if any. -->

## how it was checked

<!-- the commands you ran and what they showed. -->

- [ ] `cargo test --workspace` passes
- [ ] `cargo clippy --workspace --all-targets` reports no warnings
- [ ] no test was weakened, skipped, or ignored

## cards (delete if not a card change)

<!-- list each printing as "SET NUM", plus any reprint aliases. -->

- [ ] each new definition has a `Verified` citation naming its printing in its set module's format, with a note in my own words
- [ ] tests cover import, printed stats, and behavior, including the case any cited ruling settles
- [ ] soak smoke run finished without errors: `cargo run --release -p prizeline-cli -- soak --games 20000 --threads 4`
- [ ] new builder operations needed: none <!-- or list them and link the issue where they were agreed -->

## engine, runtime, or ffi (delete if not applicable)

- [ ] new mechanics are tested on the synthetic card set
- [ ] any new observation path has a noninterference test and a canary
- [ ] `cargo +nightly miri test -p prizeline-ffi --lib` passes <!-- only if prizeline-ffi changed -->

## numbers (delete if none)

<!-- label each number as a measurement, prediction, or simulation.
     for measurements give: cpu, os, rustc version, commit, seed, exact command, number of launches. -->

## provenance

- [ ] nothing here is derived from a proprietary game client or another simulator's source
- [ ] no card text is copied word for word, and no card images or artwork are included
- [ ] no real card name or franchise term appears in the code of any crate other than `prizeline-cards-standard`
- [ ] i have the right to submit this under the project's MIT OR Apache-2.0 license
