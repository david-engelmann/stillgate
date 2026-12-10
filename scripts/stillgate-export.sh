#!/bin/sh
# One-step read-only GitHub exporter and offline stillgate runner.
#
# Minimum GitHub token permissions (all read-only, zero write scopes):
#   - contents: read        (fetch .github/workflows YAML files when --workflows is omitted)
#   - actions: read         (list workflow runs and per-run job records)
#   - checks: read          (list commit check_runs for App-pinned required checks)
#   - statuses: read        (list commit statuses for external status checks)
#   - administration: read  (required for GET /branches/{branch}/protection and private repos;
#                            default GITHUB_TOKEN lacks administration:read so public Actions runs
#                            rely on GET /rules/branches/{branch} when classic protection returns 403/404)
#
# Dependencies: gh, jq, base64 (only used to decode GitHub Contents API JSON).
set -eu

usage() {
    cat <<'EOF' >&2
usage: stillgate-export.sh [--repo OWNER/REPO [--branch BRANCH] | --repos LIST | --repos-file FILE]
                           [--out DIR] [--workflows DIR] [--runs N] [--commits N]
                           [--stillgate BIN] [--markdown] [--check] [--export-only]
EOF
    exit 2
}

need_cmd() {
    if ! command -v "$1" >/dev/null 2>&1; then
        echo "stillgate-export error: required command '$1' not found" >&2
        exit 2
    fi
}

REPO=""
BRANCH="main"
REPOS_LIST=""
REPOS_FILE=""
OUT_DIR=""
LOCAL_WORKFLOWS=""
RUNS=30
COMMITS=10
STILLGATE_BIN="${STILLGATE_BIN:-stillgate}"
MARKDOWN=0
CHECK=0
EXPORT_ONLY=0

while [ "$#" -gt 0 ]; do
    case "$1" in
        --repo)
            [ "$#" -ge 2 ] || usage
            REPO="$2"
            shift 2
            ;;
        --branch)
            [ "$#" -ge 2 ] || usage
            BRANCH="$2"
            shift 2
            ;;
        --repos)
            [ "$#" -ge 2 ] || usage
            REPOS_LIST="$2"
            shift 2
            ;;
        --repos-file)
            [ "$#" -ge 2 ] || usage
            REPOS_FILE="$2"
            shift 2
            ;;
        --out)
            [ "$#" -ge 2 ] || usage
            OUT_DIR="$2"
            shift 2
            ;;
        --workflows)
            [ "$#" -ge 2 ] || usage
            LOCAL_WORKFLOWS="$2"
            shift 2
            ;;
        --runs)
            [ "$#" -ge 2 ] || usage
            RUNS="$2"
            shift 2
            ;;
        --commits)
            [ "$#" -ge 2 ] || usage
            COMMITS="$2"
            shift 2
            ;;
        --stillgate)
            [ "$#" -ge 2 ] || usage
            STILLGATE_BIN="$2"
            shift 2
            ;;
        --markdown)
            MARKDOWN=1
            shift
            ;;
        --check)
            CHECK=1
            shift
            ;;
        --export-only)
            EXPORT_ONLY=1
            shift
            ;;
        -h|--help)
            usage
            ;;
        *)
            echo "stillgate-export error: unknown argument '$1'" >&2
            usage
            ;;
    esac
done

need_cmd gh
need_cmd jq
if [ "$EXPORT_ONLY" -eq 0 ]; then
    need_cmd "$STILLGATE_BIN"
fi

MODE_COUNT=0
[ -n "$REPO" ] && MODE_COUNT=$((MODE_COUNT + 1))
[ -n "$REPOS_LIST" ] && MODE_COUNT=$((MODE_COUNT + 1))
[ -n "$REPOS_FILE" ] && MODE_COUNT=$((MODE_COUNT + 1))
if [ "$MODE_COUNT" -ne 1 ]; then
    echo "stillgate-export error: pass exactly one of --repo, --repos, or --repos-file" >&2
    exit 2
fi

CLEANUP_DIR=""
if [ -z "$OUT_DIR" ]; then
    CLEANUP_DIR="$(mktemp -d)"
    OUT_DIR="$CLEANUP_DIR"
    trap 'rm -rf "$CLEANUP_DIR"' EXIT INT TERM
else
    mkdir -p "$OUT_DIR"
fi

export_one_repo() {
    target_repo="$1"
    target_branch="$2"
    dest_dir="$3"
    local_wf="$4"

    mkdir -p "$dest_dir/workflows"

    # 1. Protection export: combine active branch rulesets + classic protection (when present).
    rules_raw="$dest_dir/.rules.json"
    rules_err="$dest_dir/.rules.err"
    classic_raw="$dest_dir/.classic.json"
    classic_err="$dest_dir/.classic.err"
    rules_ok=0
    classic_ok=0

    if gh api --paginate "repos/$target_repo/rules/branches/$target_branch" > "$rules_raw" 2> "$rules_err"; then
        if jq -s 'add // []' "$rules_raw" > "$rules_raw.norm" 2>/dev/null; then
            mv "$rules_raw.norm" "$rules_raw"
            rules_ok=1
        fi
    fi
    if [ "$rules_ok" -eq 0 ]; then
        printf '[]\n' > "$rules_raw"
    fi

    if gh api "repos/$target_repo/branches/$target_branch/protection" > "$classic_raw" 2> "$classic_err"; then
        classic_ok=1
    else
        printf 'null\n' > "$classic_raw"
    fi

    if [ "$rules_ok" -eq 0 ] && [ "$classic_ok" -eq 0 ]; then
        rules_msg="$(tr '\n' ' ' < "$rules_err" 2>/dev/null || true)"
        classic_msg="$(tr '\n' ' ' < "$classic_err" 2>/dev/null || true)"
        rm -f "$rules_raw" "$rules_err" "$classic_raw" "$classic_err"
        echo "stillgate-export error: could not read rules or branch protection for $target_repo:$target_branch (rules: ${rules_msg:-failed}; classic: ${classic_msg:-failed})" >&2
        exit 2
    fi
    if [ "$rules_ok" -eq 1 ] && [ "$classic_ok" -eq 0 ]; then
        echo "stillgate-export note: using rules/branches for $target_repo:$target_branch (classic protection unavailable, requires administration:read)" >&2
    fi

    jq -s '
        (.[0] // []) as $rules |
        (.[1] // null) as $classic |
        (if ($classic | type) == "object" and (($classic.required_status_checks // null) != null)
         then [$classic] else [] end) + $rules
    ' "$rules_raw" "$classic_raw" > "$dest_dir/protection.json"
    rm -f "$rules_raw" "$rules_err" "$classic_raw" "$classic_err"

    # 2. Workflow definitions: local directory when supplied, else GitHub Contents API.
    if [ -n "$local_wf" ]; then
        for wf_file in "$local_wf"/*.yml "$local_wf"/*.yaml; do
            [ -f "$wf_file" ] || continue
            cp "$wf_file" "$dest_dir/workflows/"
        done
    else
        wf_list="$dest_dir/.wf-list.json"
        wf_err="$dest_dir/.wf-list.err"
        if gh api "repos/$target_repo/contents/.github/workflows?ref=$target_branch" > "$wf_list" 2> "$wf_err"; then
            jq -r '.[] | select(.type == "file" and (.name | test("\\.ya?ml$"))) | .name' "$wf_list" | while IFS= read -r wf_name; do
                [ -n "$wf_name" ] || continue
                wf_item="$dest_dir/.wf-item.json"
                gh api "repos/$target_repo/contents/.github/workflows/$wf_name?ref=$target_branch" > "$wf_item"
                if jq -e '(.content // "") != ""' "$wf_item" >/dev/null 2>&1; then
                    jq -r '.content' "$wf_item" | tr -d '\n' | base64 --decode > "$dest_dir/workflows/$wf_name"
                else
                    dl_url="$(jq -r '.download_url // ""' "$wf_item")"
                    if [ -n "$dl_url" ]; then
                        curl -fsSL "$dl_url" -o "$dest_dir/workflows/$wf_name"
                    fi
                fi
                rm -f "$wf_item"
            done
        else
            wf_msg="$(tr '\n' ' ' < "$wf_err" 2>/dev/null || true)"
            rm -f "$wf_list" "$wf_err"
            echo "stillgate-export error: could not read .github/workflows for $target_repo:$target_branch (${wf_msg:-api error})" >&2
            exit 2
        fi
        rm -f "$wf_list" "$wf_err"
    fi

    # 3. History export: unfiltered recent run jobs + recent commit check_runs + statuses.
    runs_tsv="$dest_dir/.runs.tsv"
    jobs_jsonl="$dest_dir/.jobs.jsonl"
    checks_jsonl="$dest_dir/.checks.jsonl"
    statuses_jsonl="$dest_dir/.statuses.jsonl"
    : > "$jobs_jsonl"
    : > "$checks_jsonl"
    : > "$statuses_jsonl"

    gh api "repos/$target_repo/actions/runs?branch=$target_branch&per_page=$RUNS" \
        --jq '.workflow_runs[] | "\(.id)\t\(.name)"' > "$runs_tsv"
    while IFS="$(printf '\t')" read -r run_id wf_name; do
        [ -n "$run_id" ] || continue
        run_jobs="$dest_dir/.run-jobs.json"
        gh api --paginate "repos/$target_repo/actions/runs/$run_id/jobs?per_page=100" > "$run_jobs"
        jq -c --arg wf "$wf_name" '.jobs[]? | .workflow_name = (.workflow_name // $wf)' "$run_jobs" >> "$jobs_jsonl"
        rm -f "$run_jobs"
    done < "$runs_tsv"
    rm -f "$runs_tsv"

    commits_txt="$dest_dir/.commits.txt"
    gh api "repos/$target_repo/commits?sha=$target_branch&per_page=$COMMITS" --jq '.[].sha' > "$commits_txt"
    while IFS= read -r commit_sha; do
        [ -n "$commit_sha" ] || continue
        cr_json="$dest_dir/.cr.json"
        if gh api --paginate "repos/$target_repo/commits/$commit_sha/check-runs?per_page=100" > "$cr_json" 2>/dev/null; then
            jq -c '.check_runs[]?' "$cr_json" >> "$checks_jsonl"
        fi
        rm -f "$cr_json"

        st_json="$dest_dir/.st.json"
        if gh api "repos/$target_repo/commits/$commit_sha/status" > "$st_json" 2>/dev/null; then
            jq -c '.statuses[]?' "$st_json" >> "$statuses_jsonl"
        fi
        rm -f "$st_json"
    done < "$commits_txt"
    rm -f "$commits_txt"

    jobs_arr="$dest_dir/.jobs.json"
    checks_arr="$dest_dir/.checks.json"
    statuses_arr="$dest_dir/.statuses.json"
    jq -s '.' "$jobs_jsonl" > "$jobs_arr"
    jq -s '.' "$checks_jsonl" > "$checks_arr"
    jq -s '.' "$statuses_jsonl" > "$statuses_arr"
    jq -n \
        --slurpfile jobs "$jobs_arr" \
        --slurpfile check_runs "$checks_arr" \
        --slurpfile statuses "$statuses_arr" \
        '{jobs: $jobs[0], check_runs: $check_runs[0], statuses: $statuses[0]}' > "$dest_dir/history.json"
    rm -f "$jobs_jsonl" "$checks_jsonl" "$statuses_jsonl" "$jobs_arr" "$checks_arr" "$statuses_arr"
}

if [ -n "$REPO" ]; then
    export_one_repo "$REPO" "$BRANCH" "$OUT_DIR" "$LOCAL_WORKFLOWS"
    if [ "$EXPORT_ONLY" -eq 1 ]; then
        echo "exported $REPO:$BRANCH to $OUT_DIR"
        exit 0
    fi
    set -- --protection "$OUT_DIR/protection.json" --workflows "$OUT_DIR/workflows" --history "$OUT_DIR/history.json" --branch "$BRANCH"
    [ "$MARKDOWN" -eq 1 ] && set -- "$@" --markdown
    [ "$CHECK" -eq 1 ] && set -- "$@" --check
    exec "$STILLGATE_BIN" "$@"
fi

# Multi-repo mode
entries_file="$OUT_DIR/.entries.txt"
: > "$entries_file"
if [ -n "$REPOS_FILE" ]; then
    sed 's/#.*$//' "$REPOS_FILE" | tr ',' '\n' >> "$entries_file"
else
    printf '%s\n' "$REPOS_LIST" | tr ', ' '\n' >> "$entries_file"
fi

manifest_jsonl="$OUT_DIR/.manifest.jsonl"
: > "$manifest_jsonl"
idx=0
while IFS= read -r raw_spec; do
    spec="$(printf '%s' "$raw_spec" | tr -d '[:space:]')"
    [ -n "$spec" ] || continue
    case "$spec" in
        *:*)
            r_name="${spec%%:*}"
            r_branch="${spec#*:}"
            ;;
        *)
            r_name="$spec"
            r_branch="main"
            ;;
    esac
    idx=$((idx + 1))
    slug="repo-$idx"
    export_one_repo "$r_name" "$r_branch" "$OUT_DIR/$slug" ""
    jq -n \
        --arg repo "$r_name" \
        --arg branch "$r_branch" \
        --arg prot "$slug/protection.json" \
        --arg wf "$slug/workflows" \
        --arg hist "$slug/history.json" \
        '{repo: $repo, branch: $branch, protection: $prot, workflows: $wf, history: $hist}' >> "$manifest_jsonl"
done < "$entries_file"
rm -f "$entries_file"

if [ "$idx" -eq 0 ]; then
    rm -f "$manifest_jsonl"
    echo "stillgate-export error: no owner/repo[:branch] entries provided" >&2
    exit 2
fi

jq -s '{repos: .}' "$manifest_jsonl" > "$OUT_DIR/repos.json"
rm -f "$manifest_jsonl"

if [ "$EXPORT_ONLY" -eq 1 ]; then
    echo "exported $idx repositories to $OUT_DIR/repos.json"
    exit 0
fi

set -- --repos "$OUT_DIR/repos.json"
[ "$MARKDOWN" -eq 1 ] && set -- "$@" --markdown
[ "$CHECK" -eq 1 ] && set -- "$@" --check
exec "$STILLGATE_BIN" "$@"
