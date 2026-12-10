---
name: stillgate
description: Reconcile GitHub branch protection and Repository Rulesets against workflow YAML definitions and CI run history offline, catching renamed jobs, skipped if conditions, path-filtered blind spots, and mismatched App-pinned checks.
---

# Stillgate Branch-Protection Audit Skill

Use `stillgate` whenever you need proof that every required status check guarding a branch actually ran in CI instead of existing only on paper.

## When to Use This Skill

- A workflow job was renamed, filtered by `paths`, or gated by `if`, and you want to check whether required branch-protection checks still have live producers.
- A repository enforces App-pinned required checks (`integration_id`) or multiple repositories need a combined nightly audit (`--repos`).
- You want to run `scripts/stillgate-export.sh` with read-only permissions or wire `david-engelmann/stillgate@v0.28.0` into GitHub Actions.

## Quick Commands

Run offline reconciliation for a single branch.

```sh
stillgate --protection protection.json --workflows .github/workflows --history history.json --branch main --check
```

Render the human-readable Markdown table.

```sh
stillgate --protection protection.json --workflows .github/workflows --history history.json --markdown
```

Reconcile an offline multi-repo manifest.

```sh
stillgate --repos repos.json --markdown --check
```

Run the one-step read-only GitHub exporter (`gh` + `jq`).

```sh
./scripts/stillgate-export.sh --repo owner/repo --branch main --markdown --check
./scripts/stillgate-export.sh --repos "owner/service-a:main owner/service-b:release" --markdown --check
```

## Interpreting Verdicts

- `alive` At least one matching producer exists (or matching App `check_runs` / `statuses` record) and ran to a completed conclusion (`success`, `failure`, `cancelled`, `timed_out`, `neutral`).
- `skipped_only` Producer exists and ran zero steps because every completed record in the window finished with `skipped`.
- `never_run` Producer exists (or App-pinned check has zero matching runs from that `integration_id`) with zero completed runs in the window.
- `no_producer` Zero workflow jobs on the branch can produce the required context (surfaces stale `last_run_date` on renamed checks).

## Exit Codes

- `0` Reconciliation succeeded (and under `--check`, zero required checks exist on paper).
- `1` `--check` was set and at least one required check exists only on paper (`summary.paper > 0`).
- `2` Usage error, unreadable input, malformed JSON/YAML, duplicate JSON key, or missing required status checks.
