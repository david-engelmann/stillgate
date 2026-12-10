# WASM Playground

Stillgate compiles cleanly to `wasm32-unknown-unknown` with zero runtime dependencies and powers the zero-server browser [WASM Playground](https://david-engelmann.github.io/stillgate/playground/).

## What It Runs

Every reconciliation inside the playground executes the exact pure-Rust ingestion, branch filter, `strategy.matrix`, App-pin matching, duplicate-JSON-key refusal, and `stillgate-report/1` rendering pipeline inside browser memory (`playground/src/lib.rs`). Zero inputs leave your machine and zero network requests are made.

## Curated Presets

1. **Classic 4-Verdict Catch** Reproduces `examples/` showing `alive`, `skipped_only`, `no_producer` with stale date, and `never_run` (`path filtered trigger`).
2. **App-Pinned Check (`integration_id`)** Shows GitHub Actions `15368` reconciled via workflow jobs, App `4201` reconciled via `check_runs[]`, and a spoofed App `9999` run failing `--check` with exit `1`.
3. **Renamed Job Trap** Demonstrates a green merge button after renaming `verify-tarball` to `verify-package` while surfacing the stale run date.
4. **Skipped `if` Condition Illusion** Demonstrates a workflow job with an `if` guard whose `skipped` conclusion reads green in GitHub while executing zero steps.
5. **Matrix + `merge_group`** Evaluates `strategy.matrix` `exclude` rules under a `merge_group` trigger.
6. **Duplicate JSON Key Refusal** Triggers fail-closed exit code `2` when two sibling `context` keys appear in one JSON object.

## Building Locally

```sh
cargo check --locked --target wasm32-unknown-unknown --lib
cargo test --manifest-path playground/Cargo.toml --locked
wasm-pack build playground --target web --out-dir target/pkg --no-opt
```
