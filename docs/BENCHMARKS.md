# Benchmarks

Stillgate's core engine runs entirely in memory using zero external crate dependencies (`std` only) and deterministic linear/hash lookups over parsed protection, workflow, and history structures.

## Reproducing Locally

Run the self-contained synthetic benchmark in `examples/bench.rs`.

```sh
cargo run --release --locked --example bench
```

## Measured Apple Silicon Release Results (`v0.28.0`)

| Benchmark | Input shape | Iterations | Mean elapsed | Output size |
| --- | --- | --- | --- | --- |
| `examples_snapshot` | `4` checks, `2` workflows, `5` jobs | `500` | `9.277 ms` | `1,311` JSON bytes |
| `monorepo_40wf_160chk` | `160` checks, `40` workflows, `1,920` jobs | `20` | `251.259 ms` | `47,900` JSON bytes |
| `org_batch_10_repos` | `10` repos, `120` checks, `40` workflows, `1,200` jobs | `50` | `218.934 ms` | `10,500` Markdown bytes |

These timings cover full JSON duplicate-key validation, full YAML 1.1 workflow parsing, branch-filter pattern compilation, matrix expansion, reconciliation, and deterministic report serialization from raw text on every iteration.
