# Quickstart and Examples

Stillgate ships two synthetic example suites under `examples/` so every capability can be verified offline with zero API calls.

## Classic Four-Verdict Example (`examples/`)

Run the release or installed binary against `examples/` to see all four verdicts in a single table (`alive`, `skipped_only`, `no_producer` with stale date, and `never_run` with `"path filtered trigger"`).

```sh
stillgate \
  --protection examples/protection.json \
  --workflows examples/workflows \
  --history examples/history.json \
  --markdown
```

Compare against `examples/report.md` and `examples/report.json`, and run with `--check` to verify exit code `1` when `summary.paper > 0`.

```sh
stillgate \
  --protection examples/protection.json \
  --workflows examples/workflows \
  --history examples/history.json \
  --check > /dev/null; echo "exit $?"
```

## Multi-Repo and App-Pinned Example (`examples/multi-repo/`)

`examples/multi-repo/repos.json` pairs two synthetic repositories (`example-org/service-alpha` on `main` and `example-org/service-beta` on `release`). `service-alpha` pins `knowledge-review` to GitHub App `integration_id` `4201` backed by a matching `check_runs` record, while `service-beta` exposes a renamed release job (`release / publish-dry-run` vs `publish`).

```sh
stillgate --repos examples/multi-repo/repos.json --markdown
stillgate --repos examples/multi-repo/repos.json --json
stillgate --repos examples/multi-repo/repos.json --check > /dev/null; echo "exit $?"
```

Pass `--check` to exit `1` whenever any repository in the manifest carries a paper check, or `0` only when every repository is 100% alive.
