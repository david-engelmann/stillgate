# Frequently Asked Questions

## Why does Stillgate take local JSON exports instead of calling the GitHub API itself?

Security and compliance teams frequently audit branch-protection posture across restricted orgs where handing third-party binaries a `repo` or `administration` token is unacceptable. Because Stillgate makes zero network calls and spawns zero subprocesses, an operator exports two JSON files with standard `gh api` (either Repository Rulesets or classic branch protection), archives them as audit evidence, and runs `stillgate` completely offline.

## How do I make Stillgate fail a CI build when paper checks are found?

Pass `--check` (`stillgate ... --check`), which prints the full JSON or Markdown report and exits `1` whenever `summary.paper > 0` (`0` when every required check is `alive`). Without `--check`, Stillgate exits `0` on valid inputs so audit pipelines can archive the report before applying custom policy thresholds, reserving exit `2` for malformed inputs, duplicate JSON keys, or unreadable files.

## Why does the report schema still say `deadgate-report/1` and `# deadgate report`?

Stillgate was originally seeded under the name `deadgate`. Preserving `"deadgate-report/1"` in JSON and `# deadgate report` in Markdown keeps downstream consumers and pinned conformance fixtures 100% compatible across the crate and repository rename.

## How does `no_producer` still know `last_run_date` (`2026-09-20`) after a job rename?

When zero current workflow jobs can produce a required context for `--branch`, Stillgate scans the supplied execution history window for completed records loosely matching that context name, surfacing the most recent historical date (which may come from the workflow before a job rename or another workflow that emitted the same context name).

## Does Stillgate support YAML anchors, merge keys (`<<`), and multi-line block scalars in workflows?

Yes. Stillgate's pure-Rust YAML 1.1 reader is proven against recorded PyYAML 6.0.1 conformance batteries across literal and folded block scalars, anchors, aliases, merge keys, tags, and explicit `?` keys under a `4000` expansion bound.
