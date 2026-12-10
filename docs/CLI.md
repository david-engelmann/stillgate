# CLI Reference

```
usage: stillgate [-h] [-V] [--protection PROTECTION --workflows WORKFLOWS
                 --history HISTORY] [--repos REPOS] [--branch BRANCH]
                 [--json] [--markdown] [--check] [--completions SHELL]
```

## Options

| Flag | Argument | Default | Description |
| --- | --- | --- | --- |
| `-h`, `--help` | none | off | Print usage and options to standard output and exit `0` |
| `-V`, `--version` | none | off | Print `stillgate <version>` to standard output and exit `0` |
| `--protection` | `PROTECTION` | required in single-repo mode | Path to classic protection, branch rules, or Repository Rulesets JSON export |
| `--workflows` | `WORKFLOWS` | required in single-repo mode | Path to `.github/workflows` directory containing `.yml` and `.yaml` files |
| `--history` | `HISTORY` | required in single-repo mode | Path to execution history JSON (`jobs[]`, `check_runs[]`, `statuses[]`) |
| `--repos` | `REPOS` | none | Path to offline multi-repo manifest JSON (mutually exclusive with `--protection`, `--workflows`, `--history`, and `--branch`) |
| `--branch` | `BRANCH` | `main` | Audited branch name for workflow trigger filtering |
| `--json` | none | default | Emit deterministic `stillgate-report/1` (or `stillgate-batch-report/1`) JSON |
| `--markdown` | none | off | Emit deterministic Markdown report instead of JSON (mutually exclusive with `--json`) |
| `--check` | none | off | Write the selected report, then exit `1` if `summary.paper > 0` |
| `--completions` | `SHELL` | none | Print completion script for `bash`, `zsh`, `fish`, or `powershell` and exit `0` |

## Exit Codes

- `0` Reconciliation succeeded (`summary.paper == 0` when `--check` is active), or `--help`, `--version`, or `--completions` printed.
- `1` Under `--check`, at least one required check across the single repo or `--repos` batch exists only on paper (`summary.paper > 0`).
- `2` Usage error, conflicting flags, unreadable file or folder, malformed JSON or YAML, duplicate JSON key, invalid branch filter pattern, or zero required checks.

## Prefix Resolution

Long flags accept unambiguous prefixes (`--r` resolves to `--repos`, `--m` resolves to `--markdown`, `--ch` resolves to `--check`, `--co` resolves to `--completions`), while ambiguous prefixes such as `--c` refuse with usage at exit `2`.
