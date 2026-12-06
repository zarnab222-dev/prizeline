# AGENTS.md — prizeline

run `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` before reporting work complete.

- **provenance:** author every rule, mechanic, and card independently from public official rules, printed cards, and cited public rulings (`ruling_ref`). never copy decompiled clients, third-party simulator source, copyrighted card scans, or verbatim card text. (name isolation is enforced mechanically by `ip_firewall`.)
- **correctness before speed:** never weaken or skip conservation, noninterference, oracle, or canary tests. optimizations must clear their pre-registered gate in `docs/BENCHMARKS.md` or be reverted.
- **empirical honesty:** tag numbers as measurement, prediction, or simulation, and pin CPU/OS/toolchain/commit/seed/corpus on measurements.
