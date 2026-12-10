# Stillgate Documentation

Stillgate asks whether required branch-protection and ruleset checks actually ran in CI by reconciling offline protection settings, workflow YAML triggers, and job execution history.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/how-it-works-light.svg" alt="How stillgate works" width="900">
  </picture>
</p>

## Handbook Contents

- [Quickstart and Examples](EXAMPLES.md) Single-repository and multi-repository examples ready to run offline.
- [WASM Playground](PLAYGROUND.md) Zero-server browser playground presets and local WebAssembly build commands.
- [Operator Guide](GUIDE.md) Installation, input export commands, App-pinned checks, and day-two usage.
- [CLI Reference](CLI.md) Complete flag matrix, prefix resolution rules, and exit code contracts.
- [GitHub Actions and CI](CI.md) Composite GitHub Action, one-step export script, and minimum read-only token scopes.
- [Architecture](ARCHITECTURE.md) Internal pipeline stages, pure-Rust parser bounds, isolation invariants, and Gate Truth suite boundaries.
- [Wire Formats](FORMATS.md) Deterministic `stillgate-report/1` and `stillgate-batch-report/1` JSON and Markdown schemas.
- [Benchmarks](BENCHMARKS.md) Reproducible pure-memory throughput benchmarks (`examples/bench.rs`).
- [Comparison](COMPARISON.md) Technical comparison against traditional coverage, linters, policy scanners, and sibling Gate Truth tools.
- [FAQ](FAQ.md) Direct answers to common engineering, App-pinning, and CI adoption questions.
- [Roadmap](../ROADMAP.md) Shipped milestones and planned post-launch enhancements.
- [Changelog](../CHANGELOG.md) Release milestone summaries.
- [Security Policy](../SECURITY.md) Execution model and private vulnerability reporting.
- [Code of Conduct](../CODE_OF_CONDUCT.md) Community expectations and reporting channels.
- [Contributing](../CONTRIBUTING.md) Contract-first development rules and exact-final-head local gates.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/gate-truth-arc-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/gate-truth-arc-light.svg" alt="Gate Truth verification suite" width="900">
  </picture>
</p>
