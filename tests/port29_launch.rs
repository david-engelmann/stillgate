//! PORT29 discriminating pins covering App-pinned required checks (`SG-D1`),
//! external `check_runs` and `statuses` history, offline multi-repo `--repos`
//! manifests (`SG-D3`), CLI `--r`/`--m` prefix resolution and completions, and
//! pure-memory `wasm32`-compatible API equivalence.

use std::path::{Path, PathBuf};
use std::process::Command;

use stillgate::jsonvalue::{parse_json, JsonValue};
use stillgate::pytext::PyText;
use stillgate::{
    build_batch_report, build_report_full, history_window_full, load_history_full,
    load_protection_checks, load_workflows, reconcile_from_strings, reconcile_full,
    render_batch_markdown, render_json, render_markdown, RepoAudit, BATCH_FORMAT,
    GITHUB_ACTIONS_APP_ID,
};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_stillgate")
}

fn scratch_dir(slug: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("stillgate-port29-{}-{slug}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch folder");
    dir
}

#[test]
fn test_port29_app_pinned_check_alive_and_wrong_app_refused() {
    let dir = scratch_dir("app-pinned");
    let wf_dir = dir.join("workflows");
    std::fs::create_dir_all(&wf_dir).unwrap();
    // Even if a workflow job tries to spoof the same check name, an App-pinned
    // check (integration_id != 15368) must only accept check_runs from that App.
    std::fs::write(
        wf_dir.join("ci.yml"),
        "name: ci\non: push\njobs:\n  knowledge-review:\n    steps: []\n",
    )
    .unwrap();

    let prot = dir.join("protection.json");
    std::fs::write(
        &prot,
        r#"[
          {
            "type": "required_status_checks",
            "parameters": {
              "required_status_checks": [
                {"context": "knowledge-review", "integration_id": 4201}
              ]
            }
          }
        ]"#,
    )
    .unwrap();

    // Case 1: check run from a DIFFERENT app (9999) + a workflow job under `ci`
    // must NOT satisfy integration_id 4201 -> never_run and --check exits 1.
    let wrong_hist = dir.join("wrong_history.json");
    std::fs::write(
        &wrong_hist,
        r#"{
          "jobs": [
            {"name": "knowledge-review", "workflow_name": "ci", "status": "completed", "conclusion": "success", "started_at": "2026-12-01T10:00:00Z", "completed_at": "2026-12-01T10:01:00Z"}
          ],
          "check_runs": [
            {"name": "knowledge-review", "status": "completed", "conclusion": "success", "started_at": "2026-12-02T10:00:00Z", "completed_at": "2026-12-02T10:01:00Z", "app": {"id": 9999, "slug": "other-bot"}}
          ]
        }"#,
    )
    .unwrap();

    let wrong_out = Command::new(bin())
        .args([
            "--protection",
            prot.to_str().unwrap(),
            "--workflows",
            wf_dir.to_str().unwrap(),
            "--history",
            wrong_hist.to_str().unwrap(),
            "--check",
        ])
        .output()
        .expect("run wrong app");
    assert_eq!(
        wrong_out.status.code(),
        Some(1),
        "wrong app id must fail --check"
    );
    let wrong_doc = parse_json(&String::from_utf8_lossy(&wrong_out.stdout)).unwrap();
    let wrong_chk = &wrong_doc.get("checks").unwrap().as_list().unwrap()[0];
    assert_eq!(
        wrong_chk.get("status").unwrap().as_text(),
        Some("never_run")
    );
    assert_eq!(wrong_chk.get("last_run_date"), Some(&JsonValue::Null));

    // Case 2: check run from matching app.id 4201 -> alive with date and --check exit 0.
    let ok_hist = dir.join("ok_history.json");
    std::fs::write(
        &ok_hist,
        r#"{
          "check_runs": [
            {"name": "knowledge-review", "status": "completed", "conclusion": "success", "started_at": "2026-12-03T11:00:00Z", "completed_at": "2026-12-03T11:02:00Z", "app": {"id": 4201, "slug": "knowledge-reviewer"}}
          ]
        }"#,
    )
    .unwrap();

    let ok_out = Command::new(bin())
        .args([
            "--protection",
            prot.to_str().unwrap(),
            "--workflows",
            wf_dir.to_str().unwrap(),
            "--history",
            ok_hist.to_str().unwrap(),
            "--check",
        ])
        .output()
        .expect("run matching app");
    assert_eq!(
        ok_out.status.code(),
        Some(0),
        "matching app id must pass --check"
    );
    let ok_doc = parse_json(&String::from_utf8_lossy(&ok_out.stdout)).unwrap();
    let ok_chk = &ok_doc.get("checks").unwrap().as_list().unwrap()[0];
    assert_eq!(ok_chk.get("status").unwrap().as_text(), Some("alive"));
    assert_eq!(
        ok_chk.get("last_run_date").unwrap().as_text(),
        Some("2026-12-03")
    );

    let md_out = Command::new(bin())
        .args([
            "--protection",
            prot.to_str().unwrap(),
            "--workflows",
            wf_dir.to_str().unwrap(),
            "--history",
            ok_hist.to_str().unwrap(),
            "--markdown",
        ])
        .output()
        .expect("markdown app pinned");
    let md_text = String::from_utf8_lossy(&md_out.stdout);
    assert!(md_text.contains("| knowledge-review | app (integration_id 4201) | alive (app pinned check (integration_id 4201)) | 2026-12-03 |"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_port29_app_pinned_check_dead_and_actions_15368_stays_workflow() {
    assert_eq!(GITHUB_ACTIONS_APP_ID, 15368);
    let dir = scratch_dir("app-dead-and-15368");
    let wf_dir = dir.join("workflows");
    std::fs::create_dir_all(&wf_dir).unwrap();
    std::fs::write(
        wf_dir.join("ci.yml"),
        "name: ci\non: push\njobs:\n  build:\n    steps: []\n",
    )
    .unwrap();

    let prot = dir.join("protection.json");
    std::fs::write(
        &prot,
        r#"{
          "required_status_checks": {
            "checks": [
              {"context": "ci / build", "app_id": 15368},
              {"context": "external-policy", "app_id": 7777},
              {"context": "missing-actions", "app_id": 15368}
            ]
          }
        }"#,
    )
    .unwrap();

    let hist = dir.join("history.json");
    std::fs::write(
        &hist,
        r#"{
          "jobs": [
            {"name": "build", "workflow_name": "ci", "status": "completed", "conclusion": "success", "started_at": "2026-12-04T08:00:00Z", "completed_at": "2026-12-04T08:01:00Z"}
          ],
          "check_runs": [
            {"name": "missing-actions", "status": "completed", "conclusion": "success", "started_at": "2026-12-04T08:02:00Z", "completed_at": "2026-12-04T08:03:00Z", "app": {"id": 15368}},
            {"name": "external-policy", "status": "completed", "conclusion": "skipped", "started_at": "2026-12-04T09:00:00Z", "completed_at": "2026-12-04T09:00:05Z", "app": {"id": 7777}}
          ]
        }"#,
    )
    .unwrap();

    let checks = load_protection_checks(&prot).unwrap();
    let workflows = load_workflows(&wf_dir).unwrap();
    let full_history = load_history_full(&hist).unwrap();
    let entries = reconcile_full(
        &checks,
        &workflows,
        &full_history,
        &PyText::from_plain("main"),
    )
    .expect("reconcile");
    assert_eq!(entries[0].status, "alive");
    assert_eq!(entries[0].producers.len(), 1);
    // Skipped-only App check must read skipped_only (paper), not alive.
    assert_eq!(entries[1].status, "skipped_only");
    assert_eq!(entries[1].last_run_date, None);
    // 15368 stays workflow-backed, so missing workflow job still reads no_producer!
    assert_eq!(entries[2].status, "no_producer");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_port29_commit_statuses_and_check_runs_history_window() {
    let dir = scratch_dir("statuses-and-window");
    let wf_dir = dir.join("workflows");
    std::fs::create_dir_all(&wf_dir).unwrap();
    std::fs::write(
        wf_dir.join("ci.yml"),
        "name: ci\non: push\njobs:\n  lint:\n    steps: []\n",
    )
    .unwrap();

    let prot = dir.join("protection.json");
    std::fs::write(
        &prot,
        r#"{"required_status_checks": {"contexts": ["ci/external-status", "unpinned-bot-check"]}}"#,
    )
    .unwrap();

    let hist = dir.join("history.json");
    std::fs::write(
        &hist,
        r#"{
          "check_runs": [
            {"name": "unpinned-bot-check", "status": "completed", "conclusion": "neutral", "started_at": "2026-12-05T12:00:00Z", "completed_at": "2026-12-05T12:01:00Z", "app": {"id": 8888}}
          ],
          "statuses": [
            {"context": "ci/external-status", "state": "success", "created_at": "2026-11-28T07:00:00Z", "updated_at": "2026-11-29T07:00:00Z"}
          ]
        }"#,
    )
    .unwrap();

    let checks = load_protection_checks(&prot).unwrap();
    let workflows = load_workflows(&wf_dir).unwrap();
    let full_history = load_history_full(&hist).unwrap();
    let window = history_window_full(&full_history).expect("window spans check_runs + statuses");
    assert_eq!(window.get("first").unwrap().as_text(), Some("2026-11-28"));
    assert_eq!(window.get("last").unwrap().as_text(), Some("2026-12-05"));

    let report = build_report_full(
        &checks,
        &workflows,
        &full_history,
        &PyText::from_plain("main"),
        Some(window),
    )
    .unwrap();
    let rendered_checks = report.get("checks").unwrap().as_list().unwrap();
    assert_eq!(
        rendered_checks[0].get("status").unwrap().as_text(),
        Some("alive")
    );
    assert_eq!(
        rendered_checks[0].get("last_run_date").unwrap().as_text(),
        Some("2026-11-29")
    );
    assert_eq!(
        rendered_checks[1].get("status").unwrap().as_text(),
        Some("alive")
    );
    assert_eq!(
        rendered_checks[1].get("last_run_date").unwrap().as_text(),
        Some("2026-12-05")
    );

    let md = String::from_utf8(render_markdown(&report)).unwrap();
    assert!(md.contains(
        "| ci/external-status | external check | alive (external status check) | 2026-11-29 |"
    ));

    let bad_hist = dir.join("bad_status.json");
    std::fs::write(
        &bad_hist,
        r#"{"statuses": [{"context": "ci/ext", "state": "success"}]}"#,
    )
    .unwrap();
    let err = load_history_full(&bad_hist).expect_err("terminal status without timestamp refuses");
    assert!(err.message.contains("carries neither"));

    let _ = std::fs::remove_dir_all(&dir);
}

fn write_repo_fixture(root: &Path, name: &str, branch: &str, alive: bool) {
    let rdir = root.join(name);
    let wf = rdir.join("workflows");
    std::fs::create_dir_all(&wf).unwrap();
    std::fs::write(
        rdir.join("protection.json"),
        r#"{"required_status_checks": {"checks": [{"context": "ci / build"}]}}"#,
    )
    .unwrap();
    std::fs::write(
        wf.join("ci.yml"),
        format!(
            "name: ci\non:\n  push:\n    branches: [{branch}]\njobs:\n  build:\n    steps: []\n"
        ),
    )
    .unwrap();
    let hist = if alive {
        r#"{"jobs": [{"name": "build", "workflow_name": "ci", "status": "completed", "conclusion": "success", "started_at": "2026-12-06T09:00:00Z", "completed_at": "2026-12-06T09:02:00Z"}]}"#
    } else {
        r#"{"jobs": []}"#
    };
    std::fs::write(rdir.join("history.json"), hist).unwrap();
}

#[test]
fn test_port29_repos_two_repos_labeled_json_and_markdown() {
    let dir = scratch_dir("repos-two");
    write_repo_fixture(&dir, "alpha", "main", true);
    write_repo_fixture(&dir, "beta", "dev", false);

    let manifest = dir.join("repos.json");
    std::fs::write(
        &manifest,
        r#"{
          "repos": [
            {"repo": "org/alpha", "branch": "main", "protection": "alpha/protection.json", "workflows": "alpha/workflows", "history": "alpha/history.json"},
            {"repo": "org/beta", "branch": "dev", "protection": "beta/protection.json", "workflows": "beta/workflows", "history": "beta/history.json"}
          ]
        }"#,
    )
    .unwrap();

    let json_out = Command::new(bin())
        .args(["--repos", manifest.to_str().unwrap()])
        .output()
        .expect("run batch json");
    assert_eq!(json_out.status.code(), Some(0));
    let doc = parse_json(&String::from_utf8_lossy(&json_out.stdout)).unwrap();
    assert_eq!(doc.get("format").unwrap().as_text(), Some(BATCH_FORMAT));
    let summary = doc.get("summary").unwrap();
    assert_eq!(summary.get("repos"), Some(&JsonValue::Int(2)));
    assert_eq!(summary.get("required"), Some(&JsonValue::Int(2)));
    assert_eq!(summary.get("alive"), Some(&JsonValue::Int(1)));
    assert_eq!(summary.get("paper"), Some(&JsonValue::Int(1)));

    let md_out = Command::new(bin())
        .args(["--repos", manifest.to_str().unwrap(), "--markdown"])
        .output()
        .expect("run batch md");
    assert_eq!(md_out.status.code(), Some(0));
    let md = String::from_utf8_lossy(&md_out.stdout);
    assert!(md.starts_with("# stillgate batch report\n"));
    assert!(md.contains("| org/alpha | main | ci / build | ci / build | alive | 2026-12-06 |"));
    assert!(md.contains("| org/beta | dev | ci / build | ci / build | never ran | never |"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_port29_repos_check_exit_codes_and_error_refusals() {
    let dir = scratch_dir("repos-check");
    write_repo_fixture(&dir, "alpha", "main", true);
    write_repo_fixture(&dir, "beta", "main", false);

    let mixed = dir.join("mixed.json");
    std::fs::write(
        &mixed,
        r#"{
          "repos": [
            {"repo": "org/alpha", "protection": "alpha/protection.json", "workflows": "alpha/workflows", "history": "alpha/history.json"},
            {"repo": "org/beta", "protection": "beta/protection.json", "workflows": "beta/workflows", "history": "beta/history.json"}
          ]
        }"#,
    )
    .unwrap();
    let mixed_out = Command::new(bin())
        .args(["--repos", mixed.to_str().unwrap(), "--check"])
        .output()
        .expect("mixed check");
    assert_eq!(
        mixed_out.status.code(),
        Some(1),
        "any paper repo causes exit 1"
    );

    let clean = dir.join("clean.json");
    std::fs::write(
        &clean,
        r#"{
          "repos": [
            {"repo": "org/alpha", "protection": "alpha/protection.json", "workflows": "alpha/workflows", "history": "alpha/history.json"}
          ]
        }"#,
    )
    .unwrap();
    let clean_out = Command::new(bin())
        .args(["--repos", clean.to_str().unwrap(), "--check"])
        .output()
        .expect("clean check");
    assert_eq!(clean_out.status.code(), Some(0));

    let empty = dir.join("empty.json");
    std::fs::write(&empty, r#"{"repos": []}"#).unwrap();
    let empty_out = Command::new(bin())
        .args(["--repos", empty.to_str().unwrap()])
        .output()
        .expect("empty repos refuses");
    assert_eq!(empty_out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&empty_out.stderr).contains("carries no repos list"));

    let conflict = Command::new(bin())
        .args(["--repos", clean.to_str().unwrap(), "--branch", "dev"])
        .output()
        .expect("conflict");
    assert_eq!(conflict.status.code(), Some(2));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_port29_repos_cli_prefix_and_completions() {
    let dir = scratch_dir("repos-prefix");
    write_repo_fixture(&dir, "alpha", "main", true);
    let manifest = dir.join("repos.json");
    std::fs::write(
        &manifest,
        r#"{"repos": [{"repo": "org/alpha", "protection": "alpha/protection.json", "workflows": "alpha/workflows", "history": "alpha/history.json"}]}"#,
    )
    .unwrap();

    // --r resolves uniquely to --repos, while --m keeps resolving uniquely to --markdown.
    let prefix_out = Command::new(bin())
        .args(["--r", manifest.to_str().unwrap(), "--m"])
        .output()
        .expect("--r and --m");
    assert_eq!(prefix_out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&prefix_out.stdout).starts_with("# stillgate batch report\n"));

    for shell in ["bash", "zsh", "fish", "powershell"] {
        let comp = Command::new(bin())
            .args(["--completions", shell])
            .output()
            .expect("completions");
        assert_eq!(comp.status.code(), Some(0));
        assert!(
            String::from_utf8_lossy(&comp.stdout).contains("repos"),
            "{shell} completions must include --repos"
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_port29_in_memory_api_matches_disk_examples_byte_for_byte() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples");
    let prot_text = std::fs::read_to_string(root.join("protection.json")).unwrap();
    let hist_text = std::fs::read_to_string(root.join("history.json")).unwrap();
    let ci_yml = std::fs::read_to_string(root.join("workflows/ci.yml")).unwrap();
    let tests_yml = std::fs::read_to_string(root.join("workflows/tests.yml")).unwrap();

    let report = reconcile_from_strings(
        &prot_text,
        &[
            ("tests.yml".to_string(), tests_yml),
            ("ci.yml".to_string(), ci_yml),
        ],
        &hist_text,
        "main",
    )
    .expect("in-memory reconcile");

    assert_eq!(
        render_json(&report).as_bytes(),
        std::fs::read(root.join("report.json")).unwrap().as_slice()
    );
    assert_eq!(
        render_markdown(&report),
        std::fs::read(root.join("report.md")).unwrap()
    );

    let batch = build_batch_report(&[RepoAudit {
        repo: "org/example".to_string(),
        report,
    }]);
    assert_eq!(batch.get("format").unwrap().as_text(), Some(BATCH_FORMAT));
    let batch_md = String::from_utf8(render_batch_markdown(&batch)).unwrap();
    assert!(
        batch_md.contains("| org/example | main | ci / build | ci / build | alive | 2026-10-15 |")
    );
}

#[test]
fn test_port29_commit_status_never_satisfies_app_pinned_check() {
    let dir = scratch_dir("status-cannot-satisfy-app");
    let wf_dir = dir.join("workflows");
    std::fs::create_dir_all(&wf_dir).unwrap();

    let prot = dir.join("protection.json");
    std::fs::write(
        &prot,
        r#"[
          {
            "type": "required_status_checks",
            "parameters": {
              "required_status_checks": [
                {"context": "knowledge-review", "integration_id": 4201}
              ]
            }
          }
        ]"#,
    )
    .unwrap();

    let hist = dir.join("history.json");
    std::fs::write(
        &hist,
        r#"{
          "statuses": [
            {"context": "knowledge-review", "state": "success", "created_at": "2026-12-06T10:00:00Z", "updated_at": "2026-12-06T10:00:00Z"}
          ]
        }"#,
    )
    .unwrap();

    let out = Command::new(bin())
        .args([
            "--protection",
            prot.to_str().unwrap(),
            "--workflows",
            wf_dir.to_str().unwrap(),
            "--history",
            hist.to_str().unwrap(),
            "--check",
        ])
        .output()
        .expect("run status vs app pinned");
    assert_eq!(out.status.code(), Some(1));
    let doc = parse_json(&String::from_utf8_lossy(&out.stdout)).unwrap();
    let chk = &doc.get("checks").unwrap().as_list().unwrap()[0];
    assert_eq!(chk.get("status").unwrap().as_text(), Some("never_run"));
    assert_eq!(chk.get("last_run_date"), Some(&JsonValue::Null));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_port29_app_pinned_check_outside_history_window_reports_window_and_exits_1() {
    let dir = scratch_dir("app-outside-window");
    let wf_dir = dir.join("workflows");
    std::fs::create_dir_all(&wf_dir).unwrap();

    let prot = dir.join("protection.json");
    std::fs::write(
        &prot,
        r#"{
          "required_status_checks": {
            "checks": [
              {"context": "security-bot", "app_id": 8810}
            ]
          }
        }"#,
    )
    .unwrap();

    let hist = dir.join("history.json");
    std::fs::write(
        &hist,
        r#"{
          "check_runs": [
            {"name": "unrelated-check", "status": "completed", "conclusion": "success", "started_at": "2026-12-01T08:00:00Z", "completed_at": "2026-12-01T08:01:00Z", "app": {"id": 8810}},
            {"name": "unrelated-check", "status": "completed", "conclusion": "success", "started_at": "2026-12-09T12:00:00Z", "completed_at": "2026-12-09T12:01:00Z", "app": {"id": 8810}}
          ]
        }"#,
    )
    .unwrap();

    let out = Command::new(bin())
        .args([
            "--protection",
            prot.to_str().unwrap(),
            "--workflows",
            wf_dir.to_str().unwrap(),
            "--history",
            hist.to_str().unwrap(),
            "--check",
        ])
        .output()
        .expect("run outside window");
    assert_eq!(out.status.code(), Some(1));
    let doc = parse_json(&String::from_utf8_lossy(&out.stdout)).unwrap();
    let window = doc.get("window").unwrap();
    assert_eq!(window.get("first").unwrap().as_text(), Some("2026-12-01"));
    assert_eq!(window.get("last").unwrap().as_text(), Some("2026-12-09"));
    let chk = &doc.get("checks").unwrap().as_list().unwrap()[0];
    assert_eq!(chk.get("status").unwrap().as_text(), Some("never_run"));
    assert_eq!(chk.get("last_run_date"), Some(&JsonValue::Null));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_port29_actions_15368_check_run_only_without_workflow_job_exits_1() {
    let dir = scratch_dir("actions-15368-checkrun-only");
    let wf_dir = dir.join("workflows");
    std::fs::create_dir_all(&wf_dir).unwrap();
    std::fs::write(
        wf_dir.join("ci.yml"),
        "name: ci\non: push\njobs:\n  build:\n    steps: []\n",
    )
    .unwrap();

    let prot = dir.join("protection.json");
    std::fs::write(
        &prot,
        r#"{"required_status_checks": {"checks": [{"context": "missing-actions", "app_id": 15368}]}}"#,
    )
    .unwrap();

    let hist = dir.join("history.json");
    std::fs::write(
        &hist,
        r#"{
          "check_runs": [
            {"name": "missing-actions", "status": "completed", "conclusion": "success", "started_at": "2026-12-04T08:02:00Z", "completed_at": "2026-12-04T08:03:00Z", "app": {"id": 15368}}
          ]
        }"#,
    )
    .unwrap();

    let json_out = Command::new(bin())
        .args([
            "--protection",
            prot.to_str().unwrap(),
            "--workflows",
            wf_dir.to_str().unwrap(),
            "--history",
            hist.to_str().unwrap(),
            "--check",
        ])
        .output()
        .expect("run 15368 check_run only");
    assert_eq!(json_out.status.code(), Some(1));
    let doc = parse_json(&String::from_utf8_lossy(&json_out.stdout)).unwrap();
    let chk = &doc.get("checks").unwrap().as_list().unwrap()[0];
    assert_eq!(chk.get("status").unwrap().as_text(), Some("no_producer"));

    let md_out = Command::new(bin())
        .args([
            "--protection",
            prot.to_str().unwrap(),
            "--workflows",
            wf_dir.to_str().unwrap(),
            "--history",
            hist.to_str().unwrap(),
            "--markdown",
            "--check",
        ])
        .output()
        .expect("run 15368 markdown");
    assert_eq!(md_out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&md_out.stdout)
        .contains("| missing-actions | none | no producer | never |"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_port29_repos_missing_repo_dir_returns_named_error_and_exit_2() {
    let dir = scratch_dir("repos-missing-entry");
    write_repo_fixture(&dir, "alpha", "main", true);

    let manifest = dir.join("repos.json");
    std::fs::write(
        &manifest,
        r#"{
          "repos": [
            {"repo": "org/alpha", "branch": "main", "protection": "alpha/protection.json", "workflows": "alpha/workflows", "history": "alpha/history.json"},
            {"repo": "org/missing", "branch": "main", "protection": "missing/protection.json", "workflows": "missing/workflows", "history": "missing/history.json"}
          ]
        }"#,
    )
    .unwrap();

    let out = Command::new(bin())
        .args(["--repos", manifest.to_str().unwrap()])
        .output()
        .expect("run missing repo manifest");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("missing/protection.json"));

    let _ = std::fs::remove_dir_all(&dir);
}
