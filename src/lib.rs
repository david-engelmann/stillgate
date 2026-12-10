//! `stillgate` asks whether required CI status checks actually ran.
//!
//! Given three local exports (branch protection or repository ruleset JSON,
//! a `.github/workflows` folder, and a job, check-run, or commit-status history
//! JSON export), `stillgate` reconciles every required status check for a
//! target branch with zero network calls and classifies each check as `alive`,
//! `skipped_only`, `never_run`, or `no_producer` under the stable
//! `stillgate-report/1` and `stillgate-batch-report/1` JSON and Markdown schemas.

pub mod completions;
pub mod dates;
pub mod errors;
pub mod ingest;
pub mod jsonvalue;
pub mod printable;
pub mod pytext;
pub mod reconcile;
pub mod report;
pub mod yaml;
pub mod yamlvalue;

pub use errors::StillgateError;
pub use ingest::{
    history_window, history_window_full, load_history, load_history_full, load_manifest,
    load_protection, load_protection_checks, load_workflows, parse_history_full_str,
    parse_history_str, parse_manifest_str, parse_protection_checks_str, parse_protection_str,
    parse_workflows_mem, CheckRunRecord, CommitStatusRecord, History, JobInfo, ManifestEntry,
    Record, RequiredCheck, Workflow, GITHUB_ACTIONS_APP_ID,
};
pub use reconcile::{
    app_pinned_note, reconcile, reconcile_full, workflow_fires, CheckEntry, Producer,
    NOTE_EXTERNAL_STATUS, NOTE_IF_CONDITION, NOTE_PATH_FILTERED,
};
pub use report::{
    build_batch_report, build_report, build_report_full, render_batch_markdown, render_json,
    render_markdown, RepoAudit, BATCH_FORMAT, FORMAT,
};

/// Reconcile a single branch strictly in memory from raw JSON/YAML strings,
/// returning a built `stillgate-report/1` JSON value (`wasm32-unknown-unknown`
/// compatible).
pub fn reconcile_from_strings(
    protection_json: &str,
    workflow_files: &[(String, String)],
    history_json: &str,
    branch: &str,
) -> Result<jsonvalue::JsonValue, StillgateError> {
    let checks = parse_protection_checks_str(protection_json, "protection.json")?;
    let workflows = parse_workflows_mem(workflow_files)?;
    let history = parse_history_full_str(history_json, "history.json")?;
    let window = history_window_full(&history);
    let branch_text = pytext::PyText::from_plain(branch);
    build_report_full(&checks, &workflows, &history, &branch_text, window)
}
