# AGENTS.md — prizeline

run `cargo test --workspace` before reporting changes complete.

- **provenance and ip firewall:** author every rule, mechanic, and card independently from public official rules, printed cards, and cited public rulings (`ruling_ref`). never copy or mirror decompiled `MatchLogic.dll` schemas/enums, AGPL Deckpal code, copyrighted card scans, or verbatim card prose. keep real-card names strictly inside `prizeline-cards-standard`.
- **correctness before speed:** never weaken or skip noninterference, conservation, reference-oracle, or canary leak tests to hit a throughput target. any optimization (undo journal, custom ring buffers, INT8 inference, JIT) must clear its pre-registered gate in `docs/BENCHMARKS.md` or be reverted.
- **empirical honesty:** distinguish measurements from predictions and unverified hypotheses. pin CPU/host, ruleset revision, seeds, and deck corpus on every benchmark claim.
- **unresolved owner decisions:** do not silently decide open scientific or product gates listed in `docs/ROADMAP.md` (estimand, held-out generalization split, parity coverage cap, v0.1 deck pair); ask first.
- **cross-family audit:** audit non-Codex engine/search/math work with `gpt-6.2-astra` and verify Anthropic technical/math outputs independently.
