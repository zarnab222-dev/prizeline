# AGENTS.md — prizeline

CI, `ip_firewall`, and `workspace_policy` enforce tests, clippy, zero external deps, name isolation, `unsafe` confinement, and Miri. Remaining judgment calls:

- **provenance:** author every rule, mechanic, and card independently from public official rules, printed cards, and cited public rulings (`ruling_ref`). never copy decompiled clients, third-party simulator source, copyrighted card scans, or verbatim card text.
- **correctness before speed:** never weaken conservation, noninterference, oracle, or canary tests. keep optimizations only if they clear their pre-registered gate in `docs/BENCHMARKS.md`.
- **empirical honesty:** tag numbers as measurement, prediction, or simulation, and pin CPU/OS/toolchain/commit/seed/corpus on measurements.
