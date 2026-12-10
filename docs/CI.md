# GitHub Actions and CI

Stillgate ships a composite GitHub Action (`action.yml`) and a standalone POSIX export script (`scripts/stillgate-export.sh`) so repositories and organization fleets can run nightly or PR-gated audits without sacrificing the offline Rust binary invariant.

## Token Permissions (Minimum Read-Only Scopes)

Every exported API call requires read-only permissions and zero write scopes. Default Actions `GITHUB_TOKEN` lacks `administration: read`, so it cannot call classic `GET /branches/{branch}/protection` and relies on active rulesets from `GET /rules/branches/{branch}` on public repositories (pass a read-only token carrying `administration: read` to export classic branch protection or private repositories).

| REST endpoint | Minimum fine-grained PAT or GitHub App permission | Default `GITHUB_TOKEN` |
| --- | --- | --- |
| `GET /repos/{owner}/{repo}/rules/branches/{branch}` | Public repo read or `administration: read` (private) | Yes (public) |
| `GET /repos/{owner}/{repo}/branches/{branch}/protection` | `administration: read` | No |
| `GET /repos/{owner}/{repo}/contents/.github/workflows` | `contents: read` (only when remote) | Yes |
| `GET /repos/{owner}/{repo}/actions/runs` and `runs/{id}/jobs` | `actions: read` | Yes |
| `GET /repos/{owner}/{repo}/commits/{sha}/check-runs` | `checks: read` | Yes |
| `GET /repos/{owner}/{repo}/commits/{sha}/status` | `statuses: read` | Yes |

## Single-Repository Action Usage

```yaml
- name: Reconcile required branch-protection checks
  uses: david-engelmann/stillgate@v0.28.0
  with:
    repo: ${{ github.repository }}
    branch: main
    workflows: .github/workflows
    token: ${{ secrets.BRANCH_PROTECTION_READ_TOKEN || github.token }}
    check: "true"
    report-out: stillgate-report.json
```

## Multi-Repository Scheduled Action Usage

```yaml
- name: Nightly fleet reconciliation
  uses: david-engelmann/stillgate@v0.28.0
  with:
    repos: |
      example-org/service-alpha:main
      example-org/service-beta:release
    token: ${{ secrets.ORG_READ_TOKEN }}
    check: "true"
    format: markdown
    report-out: stillgate-batch-report.md
```

## Offline Action Mode

When an earlier air-gapped step produces local exports, pass `protection`, `workflows`, `history` (or `repos-manifest`) with zero token passed to the Action.

## Action Inputs and Outputs

| Input | Default | Purpose |
| --- | --- | --- |
| `protection`, `workflows`, `history` | empty | Local export paths for offline single-repo reconciliation |
| `repos-manifest` | empty | Local `repos.json` path for offline `--repos` batch reconciliation |
| `repo` | empty | `owner/repo` target for one-step read-only export and audit |
| `repos` | empty | Newline- or comma-separated `owner/repo[:branch]` list for one-step multi-repo audit |
| `branch` | `main` | Audited branch for single-repo mode |
| `token` | `${{ github.token }}` | Read-only token used only when `repo` or `repos` is set |
| `runs`, `commits` | `30`, `10` | Recent workflow runs and branch commits inspected during one-step export |
| `check` | `"true"` | Fail workflow with exit `1` when `summary.paper > 0` |
| `format`, `report-out` | `json`, empty | Optional output file format (`json` or `markdown`) and path |
| `version` | `v0.28.0` | Release tag installed via SHA-256-verified `install.sh` |
| `summary` | `"true"` | Append Markdown reconciliation table to `$GITHUB_STEP_SUMMARY` |

Outputs expose `exit-code`, `summary`, `report-json`, and `report-markdown`. See [examples/github-actions-stillgate.yml](../examples/github-actions-stillgate.yml) for a full copy-pasteable workflow.
