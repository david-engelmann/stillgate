<p align="center">
  <a href="https://github.com/david-engelmann/stillgate">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/stillgate-lockup-dark.svg">
      <img src="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/stillgate-lockup-light.svg" alt="stillgate" height="58">
    </picture>
  </a>
</p>

<h3 align="center">Reconcile required branch-protection checks and repository rulesets against workflow definitions and actual CI run history.</h3>

<p align="center">A required status check can enforce nothing for weeks after a job rename, a skipped <code>if</code> condition, an App pin mismatch, or a path-filtered trigger while the merge button stays green. <code>stillgate</code> compares local exports of branch protection or GitHub Repository Rulesets, <code>.github/workflows</code>, and job, check-run, or commit-status history with zero network calls, naming every check that exists only on paper alongside the last date it actually ran.</p>

<p align="center">
  <a href="https://david-engelmann.github.io/stillgate/playground/"><b>Live WASM Playground</b></a> |
  <a href="https://github.com/david-engelmann/stillgate/blob/main/docs/GUIDE.md">Operator Guide</a> |
  <a href="https://david-engelmann.github.io/stillgate/">Published Handbook</a> |
  <a href="https://github.com/david-engelmann/stillgate/blob/main/docs/CI.md">GitHub Action</a> |
  <a href="https://github.com/david-engelmann/stillgate/tree/main/examples">Examples</a> |
  <a href="https://github.com/david-engelmann/stillgate/blob/main/docs/ARCHITECTURE.md">Architecture</a> |
  <a href="https://github.com/david-engelmann/stillgate/blob/main/docs/FORMATS.md">Wire Formats</a> |
  <a href="https://github.com/david-engelmann/stillgate/releases/tag/v0.28.0">Releases</a>
</p>

<p align="center">
  <a href="https://github.com/david-engelmann/stillgate/actions/workflows/ci.yml"><img src="https://github.com/david-engelmann/stillgate/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://david-engelmann.github.io/stillgate/"><img src="https://img.shields.io/badge/handbook-16%20chapters-059669" alt="Published Handbook"></a>
  <a href="https://david-engelmann.github.io/stillgate/playground/"><img src="https://img.shields.io/badge/playground-WASM-10b981" alt="WASM Playground"></a>
  <a href="https://crates.io/crates/stillgate"><img src="https://img.shields.io/crates/v/stillgate.svg" alt="crates.io"></a>
  <a href="https://docs.rs/stillgate"><img src="https://docs.rs/stillgate/badge.svg" alt="docs.rs"></a>
  <a href="https://github.com/david-engelmann/stillgate/releases/tag/v0.28.0"><img src="https://img.shields.io/badge/release-v0.28.0-059669" alt="Release v0.28.0"></a>
  <a href="https://github.com/david-engelmann/stillgate/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/MSRV-1.80-informational" alt="MSRV 1.80"></a>
  <a href="https://github.com/david-engelmann/stillgate/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/hero-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/hero-light.svg" alt="stillgate branch protection to verdict overview" width="900">
  </picture>
</p>

<p align="center">
  Try the compiled Rust engine directly in your browser with zero server calls on the <a href="https://david-engelmann.github.io/stillgate/playground/"><b>Live WASM Playground</b></a> (six curated presets covering Rulesets, App-pinned checks, job renames, skipped <code>if</code> conditions, <code>merge_group</code> matrices, and duplicate-key refusals).
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/money-shot.gif" alt="stillgate terminal showcase over synthetic examples" width="900">
</p>

<p align="center"><sub>Every terminal line above comes from running the compiled stillgate v0.28.0 release binary against examples/.</sub></p>

## Run it in 30 seconds

Paste the snippet below into any empty directory (no repository clone needed). It installs the SHA-256-verified release binary, writes synthetic protection, workflow, and history files, and prints the Markdown reconciliation table.

```sh
curl -fsSL https://raw.githubusercontent.com/david-engelmann/stillgate/main/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"

mkdir -p .github/workflows
cat <<'EOF' > protection.json
{"required_status_checks":{"checks":[{"app_id":15368,"context":"ci / build"},{"app_id":15368,"context":"ci / lint"},{"app_id":15368,"context":"ci / package"}]}}
EOF
cat <<'EOF' > .github/workflows/ci.yml
name: ci
on:
  pull_request:
    branches: [main]
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - run: echo ok
  lint:
    if: github.event_name == 'pull_request'
    runs-on: ubuntu-latest
    steps:
      - run: echo ok
  bundle:
    runs-on: ubuntu-latest
    steps:
      - run: echo ok
EOF
cat <<'EOF' > history.json
{"jobs":[{"name":"build","workflow_name":"ci","status":"completed","conclusion":"success","started_at":"2026-10-15T09:00:00Z","completed_at":"2026-10-15T09:04:00Z"},{"name":"lint","workflow_name":"ci","status":"completed","conclusion":"skipped","started_at":"2026-10-15T09:00:10Z","completed_at":"2026-10-15T09:00:11Z"},{"name":"package","workflow_name":"ci","status":"completed","conclusion":"success","started_at":"2026-09-20T09:00:00Z","completed_at":"2026-09-20T09:05:00Z"}]}
EOF

stillgate --protection protection.json --workflows .github/workflows --history history.json --markdown
```

```markdown
# stillgate report

Branch main. History window 2026-09-20 to 2026-10-15.

| Required check | Producing job | Status | Last ran |
| --- | --- | --- | --- |
| ci / build | ci / build | alive | 2026-10-15 |
| ci / lint | ci / lint | skipped only (job carries an if condition) | never |
| ci / package | none | no producer | 2026-09-20 |
```

`ci / build` is `alive`, `ci / lint` is `skipped only` (the workflow job ran zero steps while GitHub treated the skip as green), and `ci / package` has `no producer` because its job was renamed to `bundle` after `2026-09-20`. Add `--check` to exit `1` whenever any required check exists only on paper.

```sh
stillgate --protection protection.json --workflows .github/workflows --history history.json --check > /dev/null; echo "exit $?"
```

```
exit 1
```

Pass `--json` (the default) for `stillgate-report/1`, pass `--branch <name>` for branches other than `main`, or pass `--repos repos.json` to audit an entire fleet of repositories offline under `stillgate-batch-report/1`.

## What it covers

A required check can enforce nothing for weeks after a rename while the merge button stays green the whole time, and skipped jobs reporting success is a second documented variant of the same break. Stillgate compares protection or ruleset settings, workflow definitions, and execution history with zero network calls and names every check that exists only on paper. The boundary with its siblings is one sentence. Stillgate asks whether it ran, finaltree asks what it ran on, blindgate asks what it read.

| Area | In scope | Out of scope |
| --- | --- | --- |
| Protection inputs | Classic branch protection, GitHub Repository Rulesets, combined lists, and `integration_id` / `app_id` pins (`15368` stays workflow-backed) | Evaluating organization-wide `conditions.ref_name` patterns outside branch-scoped exports |
| Workflow inputs | `.github/workflows/*.yml` and `*.yaml`, `push`, `pull_request`, `pull_request_target`, `merge_group`, ordered branch globs, `paths`, `if`, and static `strategy.matrix` | Evaluating runtime `${{ ... }}` expressions or external reusable workflow calls (`uses`) |
| History inputs | `jobs[]`, App `check_runs[]` matched by `app.id`, and commit `statuses[]`, rejecting duplicate JSON keys at any nesting depth | Querying the GitHub API from inside the Rust binary (use `scripts/stillgate-export.sh` or `action.yml`) |
| Reports and batch mode | Deterministic `stillgate-report/1`, `stillgate-batch-report/1` (`--repos`), Markdown tables (`--markdown`), and `--check` CI gating | Judging which files a check opened (`blindgate`) or which git tree it evaluated (`finaltree`) |
| Platforms | Static Linux `musl`, macOS (`aarch64`, `x86_64`), Windows (`x86_64`), and in-browser `wasm32-unknown-unknown` | Running live network probes inside the Rust library or CLI |

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/how-it-works-light.svg" alt="How stillgate reconciles branch protection against CI history" width="900">
  </picture>
</p>

## Install

Releases ship static Linux `musl` archives (zero glibc version dependency across Debian 12, RHEL 9, Ubuntu 22.04+, and Alpine), macOS archives (`aarch64` and `x86_64`), and a Windows `x86_64` `.zip` archive on the [Releases](https://github.com/david-engelmann/stillgate/releases) page, each carrying `.sha256`, combined `SHA256SUMS`, and GitHub SLSA build provenance attestations.

```sh
# Linux (static musl) and macOS (SHA-256 verified)
curl -fsSL https://raw.githubusercontent.com/david-engelmann/stillgate/main/install.sh | sh

# Homebrew (macOS and Linux, SHA-256 verified)
brew install david-engelmann/tap/stillgate

# From crates.io or cargo-binstall (Rust 1.80+)
cargo install stillgate --locked
cargo binstall stillgate
```

On Windows PowerShell, use `install.ps1` to verify and install the `x86_64-pc-windows-msvc` `.zip` release.

```powershell
powershell -ExecutionPolicy Bypass -File install.ps1
$env:PATH = "$env:LOCALAPPDATA\stillgate\bin;$env:PATH"
```

From a local checkout, `cargo build --release --locked` leaves the binary at `target/release/stillgate`, and `--completions bash|zsh|fish|powershell` emits shell completion scripts.

## GitHub Action and One-Step Export

Wire `david-engelmann/stillgate@v0.28.0` directly into GitHub Actions for one-step read-only export, `$GITHUB_STEP_SUMMARY` Markdown tables, and `--check` failure gating on either one repository or an organization list (`repos`).

```yaml
- name: Reconcile required branch-protection checks
  uses: david-engelmann/stillgate@v0.28.0
  with:
    repo: ${{ github.repository }}
    branch: main
    workflows: .github/workflows
    token: ${{ secrets.BRANCH_PROTECTION_READ_TOKEN || github.token }}
    check: "true"
```

From any terminal with `gh` and `jq`, `scripts/stillgate-export.sh` exports active rulesets, classic protection, `.github/workflows`, recent job records, commit `check_runs`, and commit `statuses` using read-only scopes (`contents`, `actions`, `checks`, `statuses`, and `administration` on private repos), then runs `stillgate` offline.

```sh
# Single repository
./scripts/stillgate-export.sh --repo owner/repo --branch main --markdown --check

# Multiple repositories in one combined batch report
./scripts/stillgate-export.sh --repos "owner/service-a:main owner/service-b:release" --markdown --check
```

See [examples/github-actions-stillgate.yml](https://github.com/david-engelmann/stillgate/blob/main/examples/github-actions-stillgate.yml), [examples/multi-repo/](https://github.com/david-engelmann/stillgate/tree/main/examples/multi-repo), and the [GitHub Actions and CI Guide](https://github.com/david-engelmann/stillgate/blob/main/docs/CI.md).

## Benchmarks and Verification

Measured with `cargo run --release --locked --example bench` (Apple Silicon release build, pure-memory synthetic snapshots)

| Workload | Input shape | Mean elapsed | Output bytes |
| --- | --- | --- | --- |
| `examples_snapshot` | `4` required checks, `2` workflows, `5` jobs | `9.28 ms` | `1,311` (`JSON`) |
| `monorepo_40wf_160chk` | `160` required checks, `40` workflows, `1,920` jobs | `251.26 ms` | `47,900` (`JSON`) |
| `org_batch_10_repos` | `10` repos, `120` checks, `40` workflows, `1,200` jobs | `218.93 ms` | `10,500` (`Markdown`) |

Run the full local gate from a clean checkout.

```sh
cargo test --locked
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo check --locked --target wasm32-unknown-unknown --lib
cargo test --manifest-path playground/Cargo.toml --locked
cargo package --locked
```

### Exit codes

- `0` Reconciliation succeeded (and `summary.paper == 0` under `--check`), or `--help`, `--version`, or `--completions` printed.
- `1` Under `--check` only, at least one required status check exists only on paper (`summary.paper > 0`).
- `2` CLI usage error, conflicting format flags, unreadable or missing file or `--repos` target, malformed JSON or YAML, duplicate JSON key, invalid filter pattern, or missing required status checks.

## The Gate Truth Suite

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/gate-truth-arc-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/gate-truth-arc-light.svg" alt="Gate Truth verification suite architecture" width="900">
  </picture>
</p>

| Tool | Question answered | Primary evidence |
| --- | --- | --- |
| [stillgate](https://github.com/david-engelmann/stillgate) | Did the required check actually run? | Branch protection, Rulesets, App pins, workflow YAML, and CI history |
| [finaltree](https://github.com/david-engelmann/finaltree) | What tree did CI actually evaluate? | Commit and tree lineage across merge queues |
| [blindgate](https://github.com/david-engelmann/blindgate) | What files did the gate actually read? | Linux `strace` descriptor and path reconstruction |
| [ostensible](https://github.com/david-engelmann/ostensible) | Can the test actually fail? | Static tautology scan and 4-family `pytest` mutants |
| [canaryfield](https://github.com/david-engelmann/canaryfield) | Does the harness catch planted defects? | 260+ seeded Python defect classes across real gates |
| [greenharvest](https://github.com/david-engelmann/greenharvest) | Which tests earn their CI runtime? | Marginal defect-catch value per second of execution |

## Documentation

| If you want to... | Read |
| --- | --- |
| Try the engine live in browser memory | [Live WASM Playground](https://david-engelmann.github.io/stillgate/playground/) and [Playground Guide](https://github.com/david-engelmann/stillgate/blob/main/docs/PLAYGROUND.md) |
| Browse the searchable handbook | [Published Handbook](https://david-engelmann.github.io/stillgate/) |
| Install, export inputs, and run day-two audits | [Operator Guide](https://github.com/david-engelmann/stillgate/blob/main/docs/GUIDE.md), [CLI Reference](https://github.com/david-engelmann/stillgate/blob/main/docs/CLI.md), and [CI Action Guide](https://github.com/david-engelmann/stillgate/blob/main/docs/CI.md) |
| Run the single-repo and multi-repo examples | [Examples Guide](https://github.com/david-engelmann/stillgate/blob/main/docs/EXAMPLES.md) and [Examples](https://github.com/david-engelmann/stillgate/tree/main/examples) |
| Understand parser bounds, engine phases, and benchmarks | [Architecture](https://github.com/david-engelmann/stillgate/blob/main/docs/ARCHITECTURE.md) and [Benchmarks](https://github.com/david-engelmann/stillgate/blob/main/docs/BENCHMARKS.md) |
| Integrate JSON or batch report schemas | [Wire Formats](https://github.com/david-engelmann/stillgate/blob/main/docs/FORMATS.md) |
| Compare `stillgate` against linters and policy scanners | [Comparison](https://github.com/david-engelmann/stillgate/blob/main/docs/COMPARISON.md) and [FAQ](https://github.com/david-engelmann/stillgate/blob/main/docs/FAQ.md) |
| Review roadmap, conduct, security, and contribution gates | [Roadmap](https://github.com/david-engelmann/stillgate/blob/main/ROADMAP.md), [Security Policy](https://github.com/david-engelmann/stillgate/blob/main/SECURITY.md), [Code of Conduct](https://github.com/david-engelmann/stillgate/blob/main/CODE_OF_CONDUCT.md), and [Contributing](https://github.com/david-engelmann/stillgate/blob/main/CONTRIBUTING.md) |
## Status

Seed is done and the seed commit sits on the local main branch. The contract in CONTRACT.md holds the obligations for this repo, and the seed concept stands as slice 1.

Slice 2 is built on a local branch as the Round 1 work increment. The slice 2 obligations in CONTRACT.md are met by the test suite. Stillgate ingests a branch protection export, a folder of workflow definitions, and an execution history export, all as local files and with no network call at any point, and it reconciles every required status check against the jobs that can produce it for the branch and the records those jobs left behind in the history window. A check that ran to a conclusion reads alive with its last run date, and a check that exists only on paper is named in one of the three paper kinds, no producer, never ran, or skipped only. The rename case reads no producer with the stale date of its last run under the old name standing beside it as the evidence. The two skip shapes are told apart, because a job skipped inside a firing workflow satisfies the requirement without running and reads skipped only, while a path filtered trigger creates no run at all and its check reads never ran with the note standing on it. The report renders as JSON under the format name stillgate-report/1 and as a markdown table from the same facts, deterministic byte for byte on the same inputs, and a committed example under examples shows one check of each kind. AGENTS.md stands in this repo, the canonical template of the program with this repo's annex below its marked line. Pinned formats stand at stillgate-report/1. The Round 1 review fixes recorded in CONTRACT.md tighten the readings the two reviews found loose, so a run now counts toward a check only from the workflow that produces it, a matrix combination counts only in the exact form the matrix generates, branch filters follow the GitHub filter pattern rules in the order they are written, a written filter is never read as no filter, and the path filtered note stands only on a never ran check whose absence the filter explains.

Closed rounds stand at 28 of 100. Round 1 closed after audit and two-axis review and red team and owner approval, with the review fixes landed on the same branch.

Round 2 is built on a local branch with its reviews and its fix pass complete. Both review axes approved the port, and the red team returned a reject on the YAML reader that the fix pass closed, a stack abort inside the stated nesting bound, a signed point first float family, indicator led tokens in flow position, a byte order mark standing in a workflow name, and nine minors across the readers, each now pinned by recorded witnesses. The duplicate key refusal of the Round 2 amendment stands in the Python package, and the first Rust port slice stands beside it as the crate at the repo root, carrying the three ingestions and the reconciliation and both report renderings behind a binary with the flags of the Python command. The port is held to the Python reading by a conformance suite recorded from it, and the Python package stands as its behavioral specification.

Round 3 is built on a local branch with its reviews complete. The closing slice of the Rust port stands landed in the tree: the binary carries the Python command line whole behind its one flat argument surface, and the Python package and its suite stand retired, so the repo is Rust whole. A recorded command line battery drawn from the Python holds the shell to the Python's answers byte for byte, and the standing recorded conformance holds the core the same way. The readers' nesting bound of 4000 stands as a stated port limit where the Python reads deeper in the JSON documents, and the deep workflow reading the Python dies on stands as the YAML reader's stated direction from the first port slice. The committed examples regenerate byte identical through the new binary.

Round 4 is built on a local branch with its reviews complete. The block scalar slice of Rust port slice 3 stands landed in the tree: the YAML reader reads literal and folded block scalars standing in block position, under the header grammar and the indentation and chomping rules PORT3 states, with the tab standing and the document apparatus standing position aware against block content, and the borders of the lift, a block head in flow position or behind an anchor or a tag or standing as a key, refused as they stood. The slice is proven by a corpus recorded from PyYAML 6.0.1 with the generator the repo keeps under tools, and by the pins of PORT3-1 to PORT3-9 standing in the suite.

Round 5 is built on a local branch with its reviews complete. The anchor, alias, and tag slice of Rust port slice 4 stands landed in the tree: the YAML reader reads anchors and aliases and merge keys and tags as PyYAML 6.0.1 reads them, under the positions and borders PORT4 states, with aliases standing as charged copies counted against the expansion bound and the key position family standing refused. The slice opened by carrying the seventeen fix pass names of Round 4 into the PORT3 proof lists, the name map, and the census, and it closes with the contract census at 188 and the recorded battery at 593 cases, proven by the generator at tools/gen_port4_recordings.py and the 45 pins of PORT4-1 to PORT4-9 standing in tests/anchors_tags.rs.

Round 6 is built on a local branch with its reviews complete. The explicit key slice of Rust port slice 5 stands landed in the tree: the YAML reader reads explicit keys in block mappings and in flow mappings as PyYAML 6.0.1 reads them, the key node standing on the question mark line or on the lines behind a bare mark, with a block scalar standing as a key among the readings and the merge key merging in its explicit spelling, and a scalar standing on the lines behind the line that carries its tag converting from its own text under the tag on both reading paths, repairing the divergence the fifth round carried as named debt. The slice closes with the contract census at 205 and the recorded battery at 640 cases, proven by the generator at tools/gen_port5_recordings.py and the seventeen pins of PORT5-1 to PORT5-7 standing in tests/explicit_keys.rs.

Part of the impatient programming portfolio, in the Gate Truth arc.

## Licence

MIT. See LICENSE.
