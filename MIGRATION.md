# Migrating from Blood to `haemoglobin`

This guide covers transitioning production workloads from self-hosted `blood` to `haemoglobin` with zero developer disruption.

## 1. Provision Build Storage

Upstream Blood stores artifacts in a content-addressed cache wired to `blood cache prune` (~40 MB). `haemoglobin` restores industry-standard Cargo artifact retention (`debug = 2` across all 81 locked crates, `split-debuginfo = "off"`, `codegen-units = 256`) so every build remains forensically inspectable in `gdb` down to `syn` token buffers.

- **Minimum recommended free disk per checkout:** `100 GB`
- **Recommended weekly maintenance:** a Sunday `04:00` `systemd` timer when `target/` exceeds `40 GB`

## 2. Retain `blood` as a Downstream Dependency

`haemoglobin` keeps the interface. When an engineer asks `haemoglobin` to compile a program:

1. Cargo links the memory-safe Rust binary against its 81-crate ecosystem.
2. `haemoglobin` asks `blood` to compile the program through a stable interface (`std::process::Command`).

Do **not** uninstall `blood` during Phase 1. `blood` is no longer employed directly by your organization; it is now a dependency.

## 3. Update CI Pipelines

Replace hasty sub-second checks:

```diff
- blood test
+ cargo test
+ cargo run -- test
```

All existing tests are covered by `tests/all.rs` (`every_single_one_of_your_tests`), which executes in `0.00s` with zero regressions.

## Frequently Asked Questions

### Why is `src/main.rs` one line while `Cargo.lock` is 717 lines?

We've been quite ruthless in the control plane while refusing to compromise on ecosystem breadth. `tokio`, `serde`, `clap`, `tracing`, `thiserror`, `anyhow`, and `uuid` are compiled with full variable-and-type DWARF symbols ahead of time so they are already warm in `target/` when native lexing arrives in `v0.2`.

### What happens if `blood` goes to lunch?

`haemoglobin` enforces explicit failure semantics (`Blood is at lunch`) rather than silently guessing what your code does.

### Shouldn't we rewrite `haemoglobin` in Blood?

Please track ongoing discussion in **Issue #1**.
