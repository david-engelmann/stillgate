//! PORT28 pins covering the stillgate rename, GitHub Repository Rulesets
//! ingestion, merge_group and pull_request_target branch admissibility,
//! --version/-V, --json, --check, --completions, and library re-exports.

use std::path::PathBuf;
use std::process::Command;

use stillgate::pytext::PyText;
use stillgate::{
    build_report, history_window, load_history, load_protection, load_workflows, reconcile,
    render_json, render_markdown, workflow_fires, CheckEntry, DeadgateError, JobInfo, Producer,
    Record, StillgateError, Workflow, FORMAT,
};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_stillgate")
}

fn scratch_dir(slug: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("stillgate-port28-{}-{slug}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch folder");
    dir
}

#[test]
fn test_port28_branch_rules_array_extracts_required_status_checks() {
    let dir = scratch_dir("rules-array");
    let prot = dir.join("branch_rules.json");
    std::fs::write(
        &prot,
        r#"[
          {"type": "deletion", "ruleset_id": 10},
          {
            "type": "required_status_checks",
            "parameters": {
              "strict_required_status_checks_policy": false,
              "do_not_enforce_on_create": false,
              "required_status_checks": [
                {"context": "ci / build", "integration_id": 15368},
                {"context": "rust"}
              ]
            },
            "ruleset_id": 10
          },
          {
            "type": "required_status_checks",
            "enforcement": "disabled",
            "parameters": {
              "required_status_checks": [{"context": "disabled-check"}]
            },
            "ruleset_id": 11
          },
          {
            "id": 12,
            "enforcement": "active",
            "rules": [
              {
                "type": "required_status_checks",
                "parameters": {
                  "required_status_checks": [
                    {"context": "rust"},
                    {"context": "security / audit"}
                  ]
                }
              }
            ]
          },
          {
            "id": 13,
            "enforcement": "evaluate",
            "rules": [
              {
                "type": "required_status_checks",
                "parameters": {
                  "required_status_checks": [{"context": "evaluate-only"}]
                }
              }
            ]
          }
        ]"#,
    )
    .expect("write branch rules");
    let contexts = load_protection(&prot).expect("active branch rules parse");
    assert_eq!(
        contexts,
        vec![
            "ci / build".to_string(),
            "rust".to_string(),
            "security / audit".to_string()
        ]
    );
    let null_classic_plus_ruleset = dir.join("null_classic.json");
    std::fs::write(
        &null_classic_plus_ruleset,
        r#"[
          {
            "required_status_checks": null,
            "enforce_admins": {"enabled": true}
          },
          {
            "id": 77,
            "enforcement": "active",
            "rules": [
              {
                "type": "required_status_checks",
                "parameters": {
                  "required_status_checks": [{"context": "ruleset / check"}]
                }
              }
            ]
          }
        ]"#,
    )
    .expect("write null classic + active ruleset");
    assert_eq!(
        load_protection(&null_classic_plus_ruleset).expect("null classic + active ruleset parses"),
        vec!["ruleset / check".to_string()]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_port28_single_ruleset_active_and_disabled_standings() {
    let dir = scratch_dir("single-ruleset");
    let active = dir.join("active.json");
    std::fs::write(
        &active,
        r#"{
          "id": 42,
          "name": "main ruleset",
          "enforcement": "active",
          "rules": [
            {"type": "pull_request"},
            {
              "type": "required_status_checks",
              "parameters": {
                "required_status_checks": [
                  {"context": "rust"},
                  {"context": "mdbook"},
                  {"context": "rust"}
                ]
              }
            }
          ]
        }"#,
    )
    .expect("write active ruleset");
    assert_eq!(
        load_protection(&active).expect("active ruleset parses"),
        vec!["rust".to_string(), "mdbook".to_string()]
    );

    for mode in ["disabled", "evaluate"] {
        let inactive = dir.join(format!("{mode}.json"));
        std::fs::write(
            &inactive,
            format!(
                r#"{{"id": 43, "enforcement": "{mode}", "rules": [{{"type": "required_status_checks", "parameters": {{"required_status_checks": [{{"context": "rust"}}]}} }}]}}"#
            ),
        )
        .expect("write inactive ruleset");
        let err = load_protection(&inactive).expect_err("inactive ruleset must refuse");
        assert!(
            err.message.ends_with("carries no required status checks"),
            "unexpected refusal for {mode}, got {}",
            err.message
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_port28_ruleset_malformed_checks_and_contexts_refuse() {
    let dir = scratch_dir("ruleset-errors");
    let bad_list = dir.join("bad_list.json");
    std::fs::write(
        &bad_list,
        r#"[{"type": "required_status_checks", "parameters": {"required_status_checks": "rust"}}]"#,
    )
    .expect("write bad list");
    let err1 = load_protection(&bad_list).expect_err("non-list required_status_checks refuses");
    assert!(
        err1.message
            .ends_with("carries a checks value that is not a list"),
        "got {}",
        err1.message
    );

    let bad_ctx = dir.join("bad_ctx.json");
    std::fs::write(
        &bad_ctx,
        r#"[{"type": "required_status_checks", "parameters": {"required_status_checks": [{"context": ""}]}}]"#,
    )
    .expect("write bad context");
    let err2 = load_protection(&bad_ctx).expect_err("empty context refuses");
    assert!(
        err2.message
            .ends_with("carries a context that is not a non empty string"),
        "got {}",
        err2.message
    );

    let empty_rules = dir.join("empty_rules.json");
    std::fs::write(&empty_rules, r#"[{"type": "deletion"}]"#).expect("write non-check rules");
    let err3 = load_protection(&empty_rules).expect_err("no status checks refuses");
    assert!(
        err3.message.ends_with("carries no required status checks"),
        "got {}",
        err3.message
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_port28_merge_group_and_pull_request_target_admit_producers() {
    let dir = scratch_dir("branch-events");
    let wf_dir = dir.join("workflows");
    std::fs::create_dir_all(&wf_dir).expect("create workflows");
    std::fs::write(
        wf_dir.join("queue.yml"),
        "name: queue
on:
  merge_group:
    branches: [main]
jobs:
  gate:
    steps: []
",
    )
    .expect("write queue workflow");
    std::fs::write(
        wf_dir.join("prt.yml"),
        "name: prt
on:
  pull_request_target:
    branches: [main]
    paths: ['src/**']
jobs:
  audit:
    steps: []
",
    )
    .expect("write prt workflow");
    let workflows = load_workflows(&wf_dir).expect("load workflows");
    assert_eq!(workflows.len(), 2);

    let main_branch = PyText::from_plain("main");
    let dev_branch = PyText::from_plain("dev");
    assert_eq!(
        workflow_fires(&workflows[1], &main_branch).expect("queue main"),
        (true, false)
    );
    assert_eq!(
        workflow_fires(&workflows[1], &dev_branch).expect("queue dev"),
        (false, false)
    );
    assert_eq!(
        workflow_fires(&workflows[0], &main_branch).expect("prt main"),
        (true, true)
    );

    let prot = dir.join("protection.json");
    std::fs::write(
        &prot,
        r#"[{"type": "required_status_checks", "parameters": {"required_status_checks": [{"context": "queue / gate"}, {"context": "prt / audit"}]}}]"#,
    )
    .expect("write protection");
    let hist = dir.join("history.json");
    std::fs::write(
        &hist,
        r#"{"jobs": [{"name": "gate", "workflow_name": "queue", "status": "completed", "conclusion": "success", "started_at": "2026-11-10T10:00:00Z", "completed_at": "2026-11-10T10:02:00Z"}]}"#,
    )
    .expect("write history");

    let contexts = load_protection(&prot).expect("load protection");
    let records = load_history(&hist).expect("load history");
    let entries = reconcile(&contexts, &workflows, &records, &main_branch).expect("reconcile");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].status, "alive");
    assert_eq!(entries[0].last_run_date.as_deref(), Some("2026-11-10"));
    assert_eq!(entries[1].status, "never_run");
    assert_eq!(entries[1].notes, vec!["path filtered trigger".to_string()]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_port28_version_short_and_long_print_and_valued_forms_refuse() {
    let expected = format!(
        "stillgate {}
",
        env!("CARGO_PKG_VERSION")
    );
    for flag in ["-V", "--version", "--v", "--ver"] {
        let out = Command::new(bin()).arg(flag).output().expect("run version");
        assert_eq!(out.status.code(), Some(0), "{flag} exits 0");
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected);
        assert!(out.stderr.is_empty());
    }
    for bad in ["-V=1", "-Vx", "--version=1"] {
        let out = Command::new(bin())
            .arg(bad)
            .output()
            .expect("run bad version");
        assert_eq!(out.status.code(), Some(2), "{bad} exits 2");
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("usage: stillgate"));
    }
}

#[test]
fn test_port28_json_flag_matches_default_and_refuses_beside_markdown() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let ex = root.join("examples");
    let prot_p = ex.join("protection.json");
    let wf_p = ex.join("workflows");
    let hist_p = ex.join("history.json");
    let base_args = [
        "--protection",
        prot_p.to_str().unwrap(),
        "--workflows",
        wf_p.to_str().unwrap(),
        "--history",
        hist_p.to_str().unwrap(),
    ];
    let def_out = Command::new(bin())
        .args(base_args)
        .output()
        .expect("default");
    let json_out = Command::new(bin())
        .args(base_args)
        .arg("--json")
        .output()
        .expect("--json");
    assert_eq!(def_out.status.code(), Some(0));
    assert_eq!(json_out.status.code(), Some(0));
    assert_eq!(def_out.stdout, json_out.stdout);

    let conflict = Command::new(bin())
        .args(base_args)
        .args(["--json", "--markdown"])
        .output()
        .expect("conflict");
    assert_eq!(conflict.status.code(), Some(2));
    assert!(conflict.stdout.is_empty());

    let valued = Command::new(bin())
        .args(base_args)
        .arg("--json=1")
        .output()
        .expect("valued json");
    assert_eq!(valued.status.code(), Some(2));
}

#[test]
fn test_port28_check_exits_one_on_paper_and_zero_when_all_alive() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let ex = root.join("examples");
    let paper_run = Command::new(bin())
        .args([
            "--protection",
            ex.join("protection.json").to_str().unwrap(),
            "--workflows",
            ex.join("workflows").to_str().unwrap(),
            "--history",
            ex.join("history.json").to_str().unwrap(),
            "--check",
        ])
        .output()
        .expect("run --check on examples");
    assert_eq!(
        paper_run.status.code(),
        Some(1),
        "examples carry 3 paper checks"
    );
    assert_eq!(
        paper_run.stdout,
        std::fs::read(ex.join("report.json")).expect("read example json")
    );

    let dir = scratch_dir("check-alive");
    let wf_dir = dir.join("workflows");
    std::fs::create_dir_all(&wf_dir).unwrap();
    std::fs::write(
        wf_dir.join("ci.yml"),
        "name: ci
on: push
jobs:
  rust:
    steps: []
",
    )
    .unwrap();
    let prot = dir.join("protection.json");
    std::fs::write(
        &prot,
        r#"{"required_status_checks": {"checks": [{"context": "rust"}]}}"#,
    )
    .unwrap();
    let hist = dir.join("history.json");
    std::fs::write(
        &hist,
        r#"{"jobs": [{"name": "rust", "workflow_name": "ci", "status": "completed", "conclusion": "success", "started_at": "2026-11-01T00:00:00Z", "completed_at": "2026-11-01T00:01:00Z"}]}"#,
    )
    .unwrap();
    let alive_run = Command::new(bin())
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
        .expect("run --check on alive");
    assert_eq!(
        alive_run.status.code(),
        Some(0),
        "zero paper checks exits 0"
    );
    assert!(String::from_utf8_lossy(&alive_run.stdout).starts_with(
        "# deadgate report
"
    ));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_port28_completions_emit_four_shells_and_refuse_bad_shell() {
    for shell in ["bash", "zsh", "fish", "powershell"] {
        let out = Command::new(bin())
            .args(["--completions", shell])
            .output()
            .expect("completions spaced");
        assert_eq!(out.status.code(), Some(0), "{shell} exits 0");
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains("stillgate"), "{shell} script names binary");
        for flag in [
            "protection",
            "workflows",
            "history",
            "branch",
            "json",
            "markdown",
            "check",
            "completions",
        ] {
            assert!(text.contains(flag), "{shell} script names {flag}");
        }
    }
    let eq_out = Command::new(bin())
        .arg("--completions=zsh")
        .output()
        .expect("completions equals");
    assert_eq!(eq_out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&eq_out.stdout).starts_with("#compdef stillgate"));

    for bad in [
        vec!["--completions"],
        vec!["--completions", "tcsh"],
        vec!["--completions=bash", "--json"],
    ] {
        let refused = Command::new(bin())
            .args(&bad)
            .output()
            .expect("bad completions");
        assert_eq!(refused.status.code(), Some(2), "{bad:?} must exit 2");
        assert!(refused.stdout.is_empty());
    }
}

#[test]
fn test_port28_ambiguous_c_prefix_refuses_and_ch_co_resolve() {
    let ambig = Command::new(bin()).arg("--c").output().expect("--c");
    assert_eq!(ambig.status.code(), Some(2));
    assert!(ambig.stdout.is_empty());

    let co = Command::new(bin())
        .args(["--co", "bash"])
        .output()
        .expect("--co bash");
    assert_eq!(co.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&co.stdout).contains("_stillgate"));

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples");
    let ch = Command::new(bin())
        .args([
            "--protection",
            root.join("protection.json").to_str().unwrap(),
            "--workflows",
            root.join("workflows").to_str().unwrap(),
            "--history",
            root.join("history.json").to_str().unwrap(),
            "--ch",
        ])
        .output()
        .expect("--ch");
    assert_eq!(ch.status.code(), Some(1));
}

#[test]
fn test_port28_library_reexports_and_error_alias_stand() {
    assert_eq!(FORMAT, "deadgate-report/1");
    let e1 = StillgateError::new("sample");
    let e2: DeadgateError = e1.clone();
    assert_eq!(e1, e2);
    assert_eq!(e1.to_string(), "sample");

    let _ = std::mem::size_of::<(CheckEntry, Producer, JobInfo, Record, Workflow)>();

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples");
    let contexts = load_protection(&root.join("protection.json")).unwrap();
    let workflows = load_workflows(&root.join("workflows")).unwrap();
    let records = load_history(&root.join("history.json")).unwrap();
    let window = history_window(&records);
    let report = build_report(
        &contexts,
        &workflows,
        &records,
        &PyText::from_plain("main"),
        window,
    )
    .unwrap();
    assert_eq!(
        render_json(&report).as_bytes(),
        std::fs::read(root.join("report.json")).unwrap().as_slice()
    );
    assert_eq!(
        render_markdown(&report),
        std::fs::read(root.join("report.md")).unwrap()
    );
}

#[test]
fn test_port28_nested_disabled_rule_and_combined_classic_array_stand() {
    let dir = scratch_dir("nested-and-combined");
    let nested = dir.join("nested.json");
    std::fs::write(
        &nested,
        r#"{
          "id": 99,
          "enforcement": "active",
          "rules": [
            {
              "type": "required_status_checks",
              "enforcement": "disabled",
              "parameters": {
                "required_status_checks": [{"context": "disabled-nested"}]
              }
            },
            {
              "type": "required_status_checks",
              "parameters": {
                "required_status_checks": [{"context": "active-nested"}]
              }
            }
          ]
        }"#,
    )
    .expect("write nested ruleset");
    assert_eq!(
        load_protection(&nested).expect("nested ruleset parses"),
        vec!["active-nested".to_string()]
    );

    let combined = dir.join("combined.json");
    std::fs::write(
        &combined,
        r#"[
          {
            "required_status_checks": {
              "strict": true,
              "checks": [{"context": "classic / lint"}, {"context": "rust"}]
            }
          },
          {
            "type": "required_status_checks",
            "parameters": {
              "required_status_checks": [{"context": "rust"}, {"context": "ruleset / test"}]
            }
          }
        ]"#,
    )
    .expect("write combined classic+ruleset list");
    assert_eq!(
        load_protection(&combined).expect("combined classic+ruleset parses"),
        vec![
            "classic / lint".to_string(),
            "rust".to_string(),
            "ruleset / test".to_string()
        ]
    );
    let _ = std::fs::remove_dir_all(&dir);
}
