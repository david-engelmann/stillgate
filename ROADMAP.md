# Stillgate Roadmap

This roadmap tracks shipped milestones and planned launch follow-ups under the contract-first program in [CONTRACT.md](CONTRACT.md). Closed round records live in the program records repository.

## Shipped (`v0.24.0` through `v0.28.0`)

- **Core reconciliation and PyYAML-arbitrated YAML 1.1 reader (`v0.24.0` through `v0.26.0`, Slices `PORT1` through `PORT27`)** Pure-Rust branch-protection, workflow, and execution-history ingestion, duplicate-JSON-key refusal, GitHub branch-filter pattern matching, `strategy.matrix` expansion, PyYAML-arbitrated YAML 1.1 reading across block scalars, anchors, aliases, merge keys, tags, `set`, `omap`, and `pairs`, and deterministic `stillgate-report/1` JSON and Markdown rendering.
- **Launch CLI surface and Repository Rulesets (`v0.27.0`, Slice `PORT28`)** Crate, binary, and wire schema alignment to `stillgate`, GitHub Repository Rulesets ingestion (`rules/branches` and single/arrayed rulesets alongside classic protection), `merge_group` and `pull_request_target` trigger admissibility, `-V` / `--version`, `--json`, `--check`, and `--completions` for `bash`, `zsh`, `fish`, and `powershell`.
- **App-pinned checks, multi-repo batching, and WASM playground (`v0.28.0`, Slice `PORT29`)** `integration_id` / `app_id` enforcement (`15368` GitHub Actions stays workflow-backed while external Apps reconcile against `check_runs[]` matching `app.id`), optional `statuses[]` commit status history, offline multi-repo `--repos` manifest mode emitting `stillgate-batch-report/1`, one-step read-only exporter `scripts/stillgate-export.sh`, composite GitHub Action `action.yml`, pure-memory `wasm32-unknown-unknown` API, zero-server browser WASM Playground, static Linux `musl` binaries, `install.ps1`, Homebrew formula, deterministic brand media, and full `mdBook` handbook.

## Planned Beyond `v0.28.0`

- **Registry distribution** Maintain live `crates.io` releases via OIDC Trusted Publishing and automated Homebrew formula SHA-256 updates on release tags.
- **Reusable workflow (`jobs.<id>.uses`) expansion** Evaluate local and cross-file reusable workflow resolution behind an explicit contract slice as real workflow corpora require it.
- **Gate Truth fleet integration** Deepen downstream examples pairing `stillgate`, `finaltree`, `blindgate`, `ostensible`, `canaryfield`, and `greenharvest`.
