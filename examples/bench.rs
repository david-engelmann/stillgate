//! Reproducible pure-memory throughput benchmark for stillgate reconciliation.

use std::hint::black_box;
use std::time::Instant;

use stillgate::pytext::PyText;
use stillgate::{
    build_batch_report, build_report_full, history_window_full, parse_history_full_str,
    parse_protection_checks_str, parse_workflows_mem, render_batch_markdown, render_json,
    RepoAudit,
};

fn build_synthetic_snapshot(
    workflow_count: usize,
    jobs_per_workflow: usize,
    runs_per_job: usize,
) -> (String, Vec<(String, String)>, String) {
    let mut check_entries = Vec::new();
    let mut workflows = Vec::with_capacity(workflow_count);
    let mut job_records = Vec::new();

    for w in 0..workflow_count {
        let wf_name = format!("wf_{w:02}");
        let mut wf_yaml = format!(
            "name: {wf_name}\non:\n  push:\n    branches: [main]\n  pull_request:\n    branches: [main]\njobs:\n"
        );
        for j in 0..jobs_per_workflow {
            let job_id = format!("job_{j:02}");
            wf_yaml.push_str(&format!(
                "  {job_id}:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo ok\n"
            ));
            let context = format!("{wf_name} / {job_id}");
            check_entries.push(format!(
                r#"{{"context": "{context}", "integration_id": 15368}}"#
            ));
            for r in 0..runs_per_job {
                let day = 1 + (r % 28);
                let conclusion = if r % 7 == 0 { "failure" } else { "success" };
                job_records.push(format!(
                    r#"{{"name": "{job_id}", "workflow_name": "{wf_name}", "status": "completed", "conclusion": "{conclusion}", "started_at": "2026-12-{day:02}T09:00:00Z", "completed_at": "2026-12-{day:02}T09:02:00Z"}}"#
                ));
            }
        }
        workflows.push((format!("{wf_name}.yml"), wf_yaml));
    }

    let protection = format!(
        r#"[{{"type": "required_status_checks", "parameters": {{"required_status_checks": [{}]}}}}]"#,
        check_entries.join(",")
    );
    let history = format!(r#"{{"jobs": [{}]}}"#, job_records.join(","));
    (protection, workflows, history)
}

fn bench_single(
    label: &str,
    protection: &str,
    workflows: &[(String, String)],
    history: &str,
    iterations: usize,
) {
    let branch = PyText::from_plain("main");
    let warm_checks = parse_protection_checks_str(protection, "protection.json").unwrap();
    let warm_wfs = parse_workflows_mem(workflows).unwrap();
    let warm_hist = parse_history_full_str(history, "history.json").unwrap();
    let warm_win = history_window_full(&warm_hist);
    let warm_rep =
        build_report_full(&warm_checks, &warm_wfs, &warm_hist, &branch, warm_win).unwrap();
    black_box(render_json(&warm_rep));

    let start = Instant::now();
    let mut out_bytes = 0usize;
    for _ in 0..iterations {
        let checks = parse_protection_checks_str(black_box(protection), "protection.json").unwrap();
        let wfs = parse_workflows_mem(black_box(workflows)).unwrap();
        let hist = parse_history_full_str(black_box(history), "history.json").unwrap();
        let win = history_window_full(&hist);
        let rep = build_report_full(&checks, &wfs, &hist, &branch, win).unwrap();
        let rendered = render_json(&rep);
        out_bytes = rendered.len();
        black_box(rendered);
    }
    let elapsed = start.elapsed();
    let ms_per_run = (elapsed.as_secs_f64() * 1_000.0) / iterations as f64;
    println!(
        "{label:<26} checks={:<4} workflows={:<3} jobs={:<5} iters={:<4} ms/run={ms_per_run:>7.3}  json_bytes={out_bytes}",
        warm_checks.len(),
        warm_wfs.len(),
        warm_hist.jobs.len(),
        iterations
    );
}

fn main() {
    println!(
        "stillgate v{} pure-memory benchmark",
        env!("CARGO_PKG_VERSION")
    );

    let ex_prot = include_str!("protection.json");
    let ex_hist = include_str!("history.json");
    let ex_wfs = vec![
        (
            "ci.yml".to_string(),
            include_str!("workflows/ci.yml").to_string(),
        ),
        (
            "tests.yml".to_string(),
            include_str!("workflows/tests.yml").to_string(),
        ),
    ];
    bench_single("examples_snapshot", ex_prot, &ex_wfs, ex_hist, 500);

    let (mono_prot, mono_wfs, mono_hist) = build_synthetic_snapshot(40, 4, 12);
    bench_single(
        "monorepo_40wf_160chk",
        &mono_prot,
        &mono_wfs,
        &mono_hist,
        20,
    );

    let (small_prot, small_wfs, small_hist) = build_synthetic_snapshot(4, 3, 10);
    let branch = PyText::from_plain("main");
    let batch_iters = 50usize;
    let start = Instant::now();
    let mut batch_md_bytes = 0usize;
    for _ in 0..batch_iters {
        let mut audits = Vec::with_capacity(10);
        for idx in 0..10 {
            let checks =
                parse_protection_checks_str(black_box(&small_prot), "protection.json").unwrap();
            let wfs = parse_workflows_mem(black_box(&small_wfs)).unwrap();
            let hist = parse_history_full_str(black_box(&small_hist), "history.json").unwrap();
            let win = history_window_full(&hist);
            let report = build_report_full(&checks, &wfs, &hist, &branch, win).unwrap();
            audits.push(RepoAudit {
                repo: format!("example-org/repo-{idx:02}"),
                report,
            });
        }
        let batch = build_batch_report(&audits);
        let md = render_batch_markdown(&batch);
        batch_md_bytes = md.len();
        black_box(md);
    }
    let elapsed = start.elapsed();
    let ms_per_run = (elapsed.as_secs_f64() * 1_000.0) / batch_iters as f64;
    println!(
        "{:<26} repos=10   checks=120  workflows=40  jobs=1200  iters={:<4} ms/run={ms_per_run:>7.3}  md_bytes={batch_md_bytes}",
        "org_batch_10_repos", batch_iters
    );
}
