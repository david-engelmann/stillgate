# Stillgate Operator Guide

Stillgate asks whether it ran. Given three offline local exports (branch protection or repository ruleset settings, `.github/workflows` YAML files, and job execution history), Stillgate reconciles every required status check for a target branch against the workflow jobs that can produce it and the run records left behind in CI history, reporting which checks are genuinely `alive` and which exist only on paper (`no_producer`, `never_run`, or `skipped_only`).

## Installation

### Building from Source

With a Rust 1.80 or newer toolchain installed, build and install directly from the repository.

```sh
cargo install --git https://github.com/david-engelmann/stillgate --locked
```

### Prebuilt Release Archive

For releases tagged from `v0.27.0` onward on Linux (`x86_64`, `aarch64` static `musl` binaries from `v0.28.0`) and macOS (`aarch64`, `x86_64`), the installer downloads the matching GitHub Release archive, verifies its SHA-256 digest, and installs `stillgate` into `$HOME/.local/bin` (or `$STILLGATE_INSTALL_DIR`).

```sh
curl -fsSL https://raw.githubusercontent.com/david-engelmann/stillgate/main/install.sh | sh
```

Pin a specific release tag by setting `STILLGATE_VERSION` (for example `STILLGATE_VERSION=v0.28.0`). Because `install.sh` does not edit shell profile files, ensure `$HOME/.local/bin` (or your custom `$STILLGATE_INSTALL_DIR`) stands on `PATH` in your shell (`export PATH="$HOME/.local/bin:$PATH"`). On Windows (`x86_64-pc-windows-msvc`), run `install.ps1` or download the `.zip` archive and its `.sha256` file from the GitHub Releases page.

## Offline Architecture and Exporting GitHub Inputs

Stillgate intentionally makes zero network calls and requires zero API tokens. All three inputs are local files on disk so security and compliance teams can audit sensitive repositories from air-gapped or read-only snapshots.

### 1. Exporting Branch Protection or Repository Rulesets (`--protection`)

Stillgate accepts all three GitHub REST protection export shapes (`duplicate` JSON object keys at any nesting level are strictly refused)

- **GitHub Branch Rules array (`repos/{owner}/{repo}/rules/branches/{branch}`)** JSON list of active rule objects where `type` equals `"required_status_checks"` and check contexts stand under `parameters.required_status_checks`.
- **GitHub Repository Ruleset object or list (`repos/{owner}/{repo}/rulesets/{id}`)** Ruleset JSON carrying `enforcement` and `rules` for rulesets targeting the audited branch (only rulesets and rules with `enforcement` set to `"active"` or omitted contribute required checks, so `"disabled"` and `"evaluate"` entries are ignored, and prefer `rules/branches/{branch}` when a repository also holds rulesets targeting other branches).
- **Classic Branch Protection (`repos/{owner}/{repo}/branches/{branch}/protection`)** JSON object carrying `required_status_checks.checks` (list of `{"context": "..."}` objects) or legacy `required_status_checks.contexts` (list of context strings).

```sh
# Modern GitHub Repository Rulesets export for a branch (paginated, exit-checked)
gh api --paginate "repos/owner/repo/rules/branches/main" > protection-pages.json
jq -s 'add' protection-pages.json > protection.json
rm -f protection-pages.json

# Or classic branch protection export
gh api "repos/owner/repo/branches/main/protection" > protection.json

# Or combine both when classic branch protection and rulesets are active together
jq -s 'flatten' classic.json rulesets.json > protection.json
```

### 2. Workflow Folder (`--workflows`)

Point `--workflows` at your repository's `.github/workflows` directory. Stillgate reads every `.yml` and `.yaml` file in filename order with its PyYAML-arbitrated YAML 1.1 reader, extracting workflow names (falling back to filename stem), `on` trigger blocks (`push`, `pull_request`, `pull_request_target`, and `merge_group` branch filters plus `paths` and `paths-ignore` filters), job identifiers, display `name` fields, `if` conditions, and `strategy.matrix` combinations (`include` and `exclude` rules included).

### 3. Exporting Job Execution History (`--history`)

Stillgate expects a JSON object carrying at least one of `"jobs"`, `"check_runs"`, or `"statuses"`. Each job record in `"jobs"` is an object carrying

- `name` Non-empty job run name as emitted by GitHub Actions (for example `"build"` or `"test (ubuntu-latest, 3.12)"`).
- `workflow_name` Workflow display name matching the producing workflow's `name` (or filename stem).
- `status` Run status string such as `"completed"`, `"in_progress"`, or `"queued"`.
- `conclusion` Run conclusion string (`"success"`, `"failure"`, `"cancelled"`, `"timed_out"`, `"neutral"`, `"skipped"`, or `null`).
- `started_at` and `completed_at` ISO 8601 timestamps (at least one timestamp is required whenever `status` is `"completed"`).

When a required check is pinned to a GitHub App via `integration_id` or `app_id` (other than GitHub Actions `15368`), Stillgate reconciles it strictly against `"check_runs"` matching both `name` and `app.id`. Unpinned checks with no workflow job producer also check non-Actions `"check_runs"` and legacy commit `"statuses"` when provided.

Use `scripts/stillgate-export.sh` for one-step read-only export across rulesets, classic protection, `.github/workflows`, unfiltered recent run jobs, and recent commit `check_runs` and `statuses`, or run `stillgate --repos repos.json` for offline multi-repo auditing. Default Actions `GITHUB_TOKEN` lacks `administration: read` and therefore cannot read `GET /branches/{branch}/protection`, so unprivileged workflow runs on public repositories use `GET /rules/branches/{branch}` ruleset data alone (or accept a read-only token carrying `administration: read` for classic branch protection and private repositories).

| Export endpoint | Minimum read-only fine-grained PAT or GitHub App permission | Default `GITHUB_TOKEN` support |
| --- | --- | --- |
| `GET /repos/{owner}/{repo}/rules/branches/{branch}` | Public repo read or `administration: read` (private) | Yes (public repos) |
| `GET /repos/{owner}/{repo}/branches/{branch}/protection` | `administration: read` | No |
| `GET /repos/{owner}/{repo}/contents/.github/workflows` | `contents: read` | Yes |
| `GET /repos/{owner}/{repo}/actions/runs` and `runs/{id}/jobs` | `actions: read` | Yes |
| `GET /repos/{owner}/{repo}/commits/{sha}/check-runs` | `checks: read` | Yes |
| `GET /repos/{owner}/{repo}/commits/{sha}/status` | `statuses: read` | Yes |

```sh
(
  set -eu
  REPO="owner/repo"
  BRANCH="main"

  gh api "repos/$REPO/actions/runs?branch=$BRANCH&per_page=30" \
    --jq '.workflow_runs[] | "\(.id)\t\(.name)"' > runs.tsv

  cp /dev/null jobs.jsonl
  while IFS="$(printf '\t')" read -r RUN_ID WF_NAME; do
    gh api --paginate "repos/$REPO/actions/runs/$RUN_ID/jobs?per_page=100" > run-jobs.json
    jq -c --arg wf "$WF_NAME" '.jobs[] | .workflow_name = (.workflow_name // $wf)' run-jobs.json >> jobs.jsonl
  done < runs.tsv
  rm -f runs.tsv run-jobs.json
  jq -s '{jobs: .}' jobs.jsonl > history.json
  rm -f jobs.jsonl
)
```

## Command Line Interface

```
usage: stillgate [-h] [-V] [--protection PROTECTION --workflows WORKFLOWS
                 --history HISTORY] [--repos REPOS] [--branch BRANCH]
                 [--json] [--markdown] [--check] [--completions SHELL]
```

Options

- `-h`, `--help` Print help text to standard output and exit `0`.
- `-V`, `--version` Print `stillgate` and the package version to standard output and exit `0`.
- `--protection PROTECTION` Path to the branch protection or repository ruleset JSON export.
- `--workflows WORKFLOWS` Path to the directory containing workflow `.yml` and `.yaml` definitions.
- `--history HISTORY` Path to the execution history JSON export.
- `--repos REPOS` Path to an offline multi-repo manifest JSON file (mutually exclusive with single-repo flags).
- `--branch BRANCH` Branch covered by the protection export (defaults to `main`).
- `--json` Emit the `stillgate-report/1` or `stillgate-batch-report/1` JSON document (default, mutually exclusive with `--markdown`).
- `--markdown` Render a Markdown table instead of the JSON document.
- `--check` Write the report unchanged, then exit `1` when `summary.paper > 0` and `0` when `summary.paper == 0`.
- `--completions SHELL` Emit shell completion script for `bash`, `zsh`, `fish`, or `powershell` and exit `0`.

Exit codes

- `0` Reconciliation succeeded (and `summary.paper == 0` when `--check` is active), or `--help`, `--version`, or `--completions` printed.
- `1` Under `--check` only, at least one required status check exists only on paper (`summary.paper > 0`).
- `2` Usage error, conflicting format flags, unreadable input file, malformed JSON or YAML, duplicate JSON key, invalid filter pattern, or missing required status checks.

## How Verdicts and Notes Are Assigned

For each required status check context in `--protection`, Stillgate finds every job in workflows whose `push`, `pull_request`, `pull_request_target`, or `merge_group` trigger admits `--branch` (matching both bare job form `<job>` and workflow-qualified form `<workflow> / <job>`, expanded across exact `strategy.matrix` combinations) and classifies the check into one of four statuses

- `alive` At least one matching producer exists for `--branch` and at least one completed history record from a producing workflow finished with `success`, `failure`, `cancelled`, `timed_out`, or `neutral`. `last_run_date` records the latest UTC date (`YYYY-MM-DD`).
- `skipped_only` At least one producer exists, zero records ran to a non-skipped conclusion, and at least one completed record finished with `"skipped"` as its `conclusion`.
- `never_run` At least one producer exists, and zero completed history records ran or skipped for it within the history window.
- `no_producer` Zero jobs in workflows admitting `--branch` can produce the required context. Stillgate searches loose historical records matching the bare or full context name so a renamed check still shows the stale `last_run_date` when it last ran under its old name.

Diagnostic notes attached to `notes`

- `"path filtered trigger"` Added on a `never_run` check when every producing workflow fires for `--branch` solely through `paths` or `paths-ignore` triggers.
- `"job carries an if condition"` Added whenever at least one producing job defines a non-empty job-level `if` condition.

## Output Schema (`stillgate-report/1`)

By default (or under `--json`), Stillgate emits a deterministic `stillgate-report/1` JSON object

- `format` Always `"stillgate-report/1"`.
- `branch` Audited branch name.
- `window` `{"first": "YYYY-MM-DD", "last": "YYYY-MM-DD"}` spanning all timestamps in `--history`, or `null` when history carries no timestamps.
- `checks` Ordered list of `{ "context", "status", "producers", "last_run_date", "notes" }` entries.
- `summary` `{ "required": N, "alive": A, "paper": P }` where `paper = required - alive`.

## Scheduled GitHub Actions Audit Example

```yaml
name: stillgate-audit

on:
  schedule:
    - cron: "0 9 * * 1"
  workflow_dispatch:

permissions:
  contents: read
  actions: read

jobs:
  audit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Export branch rulesets and recent job history
        env:
          GH_TOKEN: ${{ secrets.BRANCH_PROTECTION_READ_TOKEN }}
          REPO: ${{ github.repository }}
        run: |
          set -eu
          gh api --paginate "repos/$REPO/rules/branches/main" > /tmp/protection-pages.json
          jq -s 'add' /tmp/protection-pages.json > /tmp/protection.json
          rm -f /tmp/protection-pages.json
          gh api "repos/$REPO/actions/runs?branch=main&per_page=30" \
            --jq '.workflow_runs[] | "\(.id)\t\(.name)"' > /tmp/runs.tsv
          cp /dev/null /tmp/jobs.jsonl
          while IFS="$(printf '\t')" read -r RUN_ID WF_NAME; do
            gh api --paginate "repos/$REPO/actions/runs/$RUN_ID/jobs?per_page=100" > /tmp/run-jobs.json
            jq -c --arg wf "$WF_NAME" '.jobs[] | .workflow_name = (.workflow_name // $wf)' /tmp/run-jobs.json >> /tmp/jobs.jsonl
          done < /tmp/runs.tsv
          rm -f /tmp/runs.tsv /tmp/run-jobs.json
          jq -s '{jobs: .}' /tmp/jobs.jsonl > /tmp/history.json
          rm -f /tmp/jobs.jsonl
      - name: Install stillgate
        run: |
          curl -fsSL https://raw.githubusercontent.com/david-engelmann/stillgate/main/install.sh | sh
          echo "$HOME/.local/bin" >> "$GITHUB_PATH"
      - name: Reconcile required checks
        run: |
          stillgate \
            --protection /tmp/protection.json \
            --workflows .github/workflows \
            --history /tmp/history.json \
            --markdown \
            --check
```
