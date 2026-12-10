# Changelog

All notable changes to stillgate are recorded in this file.

## 0.28.0 on 2026-12-10

- Add GitHub App `integration_id` / `app_id` enforcement (`15368` GitHub Actions remains workflow-backed, while external App IDs reconcile strictly against matching `check_runs[]` records by `app.id`) plus optional `statuses[]` commit status ingestion in `load_history_full` and `history_window_full` (`PORT29`).
- Add offline multi-repo manifest mode via `--repos PATH`, emitting deterministic `stillgate-batch-report/1` JSON and labeled Markdown tables with aggregate `--check` exit codes (`PORT29`).
- Add one-step read-only exporter `scripts/stillgate-export.sh`, composite GitHub Action `action.yml`, `examples/multi-repo/`, `examples/github-actions-stillgate.yml`, and reproducible `examples/bench.rs` (`PORT29`).
- Add pure-memory `wasm32-unknown-unknown` APIs, isolated zero-server WASM browser playground (`playground/`), rename Linux release archives from `*-unknown-linux-gnu.tar.gz` (`v0.27.0`) to static `*-unknown-linux-musl.tar.gz` (`v0.28.0`) with `gnu` fallback preserved in `install.sh` for `v0.27.0`, add `install.ps1`, Homebrew formula, deterministic brand media + real-binary `money-shot.gif`, full `mdBook` handbook, `ROADMAP.md`, `CODE_OF_CONDUCT.md`, OIDC Trusted Publishing in `release.yml`, and multi-client agent plugins (`PORT29`).

## 0.27.0 on 2026-12-03

- Align crate, binary, installer, handbook, and pinned `stillgate-report/1` JSON and `# stillgate report` Markdown schemas for `stillgate` at `0.27.0` (`PORT28`).
- Add GitHub Repository Rulesets ingestion (`repos/{owner}/{repo}/rules/branches/{branch}` rule arrays and single or arrayed ruleset objects, ignoring non-active `disabled` and `evaluate` rulesets) alongside classic branch protection (`PORT28`).
- Widen workflow branch-trigger admissibility to `merge_group` and `pull_request_target` alongside `push` and `pull_request` (`PORT28`).
- Add `-V` and `--version`, explicit `--json`, `--check` (exit `1` when `summary.paper > 0`), `--completions bash|zsh|fish|powershell`, root library re-exports in `src/lib.rs`, cross-platform CI (`ubuntu`, `macos`, `windows`, `cargo-deny`, `clippy -D warnings`), and deterministic `mtime=0` release archives.

## 0.26.0 on 2026-11-30

- Complete slice `PORT27` across 28 closed verification rounds, adding `omap` and `pairs` merge sources in `src/yaml.rs`.

## 0.25.0 on 2026-11-29

- Complete slice `PORT26` (`set` merge sources in `src/yaml.rs`), published `mdBook` documentation, SVG diagrams, checksum-verifying `install.sh`, and multi-platform release workflow.

## 0.24.0 on 2026-11-23

- Complete slice `PORT25` across 26 closed verification rounds with pure-Rust branch-protection, workflow, and execution-history ingestion, duplicate-JSON-key refusal, GitHub branch-filter pattern matching, `strategy.matrix` expansion, PyYAML-arbitrated YAML 1.1 reading, and deterministic `stillgate-report/1` JSON and Markdown rendering.
