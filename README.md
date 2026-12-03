<p align="center">
  <a href="https://github.com/david-engelmann/stillgate">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/stillgate-lockup-dark.svg">
      <img src="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/stillgate-lockup-light.svg" alt="stillgate" height="56">
    </picture>
  </a>
</p>

<h3 align="center">Reconcile required branch-protection checks and repository rulesets against workflow definitions and actual CI run history.</h3>

<p align="center">A required status check can enforce nothing for weeks after a job rename, a skipped <code>if</code> condition, or a path-filtered trigger while the merge button stays green. <code>stillgate</code> compares local exports of branch protection or GitHub Repository Rulesets, <code>.github/workflows</code>, and job history with zero network calls, naming every check that exists only on paper alongside the last date it actually ran.</p>

<p align="center">
  <a href="https://github.com/david-engelmann/stillgate/blob/main/docs/GUIDE.md"><b>Operator Guide</b></a> |
  <a href="https://david-engelmann.github.io/stillgate/">Published Docs</a> |
  <a href="https://github.com/david-engelmann/stillgate/tree/main/examples">Examples</a> |
  <a href="https://github.com/david-engelmann/stillgate/blob/main/docs/ARCHITECTURE.md">Architecture</a> |
  <a href="https://github.com/david-engelmann/stillgate/blob/main/docs/FORMATS.md">Wire Formats</a> |
  <a href="https://github.com/david-engelmann/stillgate/blob/main/docs/COMPARISON.md">Comparison</a> |
  <a href="https://github.com/david-engelmann/stillgate/blob/main/docs/FAQ.md">FAQ</a> |
  <a href="https://github.com/david-engelmann/stillgate/releases">Releases</a>
</p>

<p align="center">
  <a href="https://github.com/david-engelmann/stillgate/actions/workflows/ci.yml"><img src="https://github.com/david-engelmann/stillgate/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://david-engelmann.github.io/stillgate/"><img src="https://img.shields.io/badge/docs-GitHub%20Pages-0284c7" alt="Published docs"></a>
  <a href="https://github.com/david-engelmann/stillgate/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/MSRV-1.80-informational" alt="MSRV 1.80"></a>
  <a href="https://github.com/david-engelmann/stillgate/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/money-shot.gif" alt="stillgate terminal showcase over synthetic examples" width="900">
</p>

<p align="center"><sub>Every terminal line above comes from running the stillgate release binary against examples/.</sub></p>

## What this is

A required check can enforce nothing for weeks after a rename while the merge button stays green the whole time, and skipped jobs reporting success is a second documented variant of the same break. No CI platform self-tests that a bad pull request still gets refused. Stillgate compares the three sources of truth, protection or ruleset settings, workflow definitions, and execution history, and names the checks that exist only on paper. The boundary with its siblings is one sentence. Stillgate asks whether it ran, finaltree asks what it ran on, blindgate asks what it read.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/how-it-works-light.svg" alt="How stillgate reconciles branch protection against CI history" width="900">
  </picture>
</p>

## Install

Install from source with Cargo (Rust 1.80 or newer) or via `cargo-binstall` and the checksum-verifying installer script on Linux and macOS (`x86_64` and `aarch64`) for releases carrying prebuilt archives (`v0.27.0` onward).

```sh
cargo install --git https://github.com/david-engelmann/stillgate --locked
```

```sh
curl -fsSL https://raw.githubusercontent.com/david-engelmann/stillgate/main/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
cargo binstall --git https://github.com/david-engelmann/stillgate stillgate
```

From a local checkout, `cargo build --release --locked` leaves the binary at `target/release/stillgate` (Windows `.zip` archives ship on the [Releases](https://github.com/david-engelmann/stillgate/releases) page, and `--completions bash|zsh|fish|powershell` emits shell completions).

## Quickstart

Clone this repository to run `stillgate` over the synthetic exports under `examples/` and emit either the Markdown table (`examples/report.md`) or the default `stillgate-report/1` JSON document (`examples/report.json`).

```sh
git clone https://github.com/david-engelmann/stillgate.git
cd stillgate
stillgate \
  --protection examples/protection.json \
  --workflows examples/workflows \
  --history examples/history.json \
  --markdown
```

```markdown
# stillgate report

Branch main. History window 2026-09-20 to 2026-10-15.

| Required check | Producing job | Status | Last ran |
| --- | --- | --- | --- |
| ci / build | ci / build | alive | 2026-10-15 |
| ci / lint | ci / lint | skipped only (job carries an if condition) | never |
| ci / package | none | no producer | 2026-09-20 |
| tests / test | tests / test | never ran (path filtered trigger) | never |
```

Pass `--json` (or omit `--markdown`) to emit the deterministic `stillgate-report/1` JSON report, pass `--check` to exit `1` whenever `summary.paper > 0`, and pass `--branch <name>` when auditing a branch other than `main`.

## Exporting Inputs from GitHub

Stillgate makes zero network calls and reads only local files. Export either GitHub Repository Rulesets (`repos/$REPO/rules/branches/$BRANCH`) or classic branch protection (`repos/$REPO/branches/$BRANCH/protection`) alongside paginated job history inside an isolated subshell with `gh` and `jq`, then hand the files to `stillgate`.

```sh
(
  set -eu
  REPO="owner/repo"
  BRANCH="main"

  # Export active branch rulesets (or use repos/$REPO/branches/$BRANCH/protection for classic protection)
  gh api --paginate "repos/$REPO/rules/branches/$BRANCH" > protection-pages.json
  jq -s 'add' protection-pages.json > protection.json
  rm -f protection-pages.json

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

  stillgate \
    --protection protection.json \
    --workflows .github/workflows \
    --history history.json \
    --branch "$BRANCH" \
    --markdown \
    --check
)
```

## Benchmarks and Verification

Run the full local gate from a clean checkout.

```sh
cargo test --locked
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo package --locked
```

Measured with the `--release` binary on synthetic workflow and history snapshots.

| Workload | Input shape | Mean elapsed |
| --- | --- | --- |
| `examples/` reconciliation | `4` required checks, `2` workflows, `2` job records | `13.9 ms` |
| Enterprise monorepo snapshot | `40` workflow YAML files, `160` required checks, `1,920` job history records | `126.1 ms` |

## The Gate Truth Suite

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/gate-truth-arc-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/stillgate/main/docs/media/gate-truth-arc-light.svg" alt="Gate Truth verification suite architecture" width="900">
  </picture>
</p>

| Tool | Question answered | Primary evidence |
| --- | --- | --- |
| [stillgate](https://github.com/david-engelmann/stillgate) | Did the required check actually run? | Branch protection, Rulesets, workflow YAML, and job history |
| [finaltree](https://github.com/david-engelmann/finaltree) | What tree did CI actually evaluate? | Commit and tree lineage across merge queues |
| [blindgate](https://github.com/david-engelmann/blindgate) | What files did the gate actually read? | Linux `strace` descriptor and path reconstruction |
| [ostensible](https://github.com/david-engelmann/ostensible) | Can the test actually fail? | Static tautology scan and 4-family `pytest` mutants |
| [canaryfield](https://github.com/david-engelmann/canaryfield) | Does the harness catch planted defects? | 260+ seeded Python defect classes across real gates |
| [greenharvest](https://github.com/david-engelmann/greenharvest) | Which tests earn their CI runtime? | Marginal defect-catch value per second of execution |

## Documentation

| If you want to... | Read |
| --- | --- |
| Browse the searchable handbook with diagrams | [Published documentation](https://david-engelmann.github.io/stillgate/) |
| Install, configure CI workflows, and run day-two operations | [Operator Guide](https://github.com/david-engelmann/stillgate/blob/main/docs/GUIDE.md) |
| Understand parser bounds, engine phases, and containment invariants | [Architecture](https://github.com/david-engelmann/stillgate/blob/main/docs/ARCHITECTURE.md) |
| Integrate JSON or text schemas into downstream tooling | [Wire Formats](https://github.com/david-engelmann/stillgate/blob/main/docs/FORMATS.md) |
| Compare `stillgate` against existing linters, coverage, and mutators | [Comparison](https://github.com/david-engelmann/stillgate/blob/main/docs/COMPARISON.md) and [FAQ](https://github.com/david-engelmann/stillgate/blob/main/docs/FAQ.md) |
| Review threat boundaries, vulnerability reporting, and contribution gates | [Security Policy](https://github.com/david-engelmann/stillgate/blob/main/SECURITY.md) and [Contributing](https://github.com/david-engelmann/stillgate/blob/main/CONTRIBUTING.md) |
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
