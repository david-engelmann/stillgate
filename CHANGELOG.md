# Changelog

All notable changes to stillgate are recorded in this file.

## 0.27.0 on 2026-12-03

- Rename crate, binary, installer, and handbook from `deadgate` to `stillgate` while preserving the pinned `deadgate-report/1` JSON and `# deadgate report` Markdown schemas byte for byte (`PORT28`).
- Add GitHub Repository Rulesets ingestion (`repos/{owner}/{repo}/rules/branches/{branch}` rule arrays and single or arrayed ruleset objects, ignoring non-active `disabled` and `evaluate` rulesets) alongside classic branch protection (`PORT28`).
- Widen workflow branch-trigger admissibility to `merge_group` and `pull_request_target` alongside `push` and `pull_request` (`PORT28`).
- Add `-V` and `--version`, explicit `--json`, `--check` (exit `1` when `summary.paper > 0`), `--completions bash|zsh|fish|powershell`, root library re-exports in `src/lib.rs`, cross-platform CI (`ubuntu`, `macos`, `windows`, `cargo-deny`, `clippy -D warnings`), and deterministic `mtime=0` release archives.

## 0.26.0 on 2026-11-30

- Complete slice `PORT27` across 28 closed verification rounds, adding `omap` and `pairs` merge sources in `src/yaml.rs`.

## 0.25.0 on 2026-11-29

- Complete slice `PORT26` (`set` merge sources in `src/yaml.rs`), published `mdBook` documentation, SVG diagrams, checksum-verifying `install.sh`, and multi-platform release workflow.

## 0.24.0 on 2026-11-23

- Complete slice `PORT25` across 26 closed verification rounds with pure-Rust branch-protection, workflow, and execution-history ingestion, duplicate-JSON-key refusal, GitHub branch-filter pattern matching, `strategy.matrix` expansion, PyYAML-arbitrated YAML 1.1 reading, and deterministic `deadgate-report/1` JSON and Markdown rendering.
