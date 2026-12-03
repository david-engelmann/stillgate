//! `stillgate` asks whether required CI status checks actually ran.
//!
//! Given three local exports (branch protection or repository ruleset JSON,
//! a `.github/workflows` folder, and a job execution history JSON export),
//! `stillgate` reconciles every required status check for a target branch
//! with zero network calls and classifies each check as `alive`,
//! `skipped_only`, `never_run`, or `no_producer` under the stable
//! `deadgate-report/1` JSON and Markdown schemas.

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

pub use errors::{DeadgateError, StillgateError};
pub use ingest::{
    history_window, load_history, load_protection, load_workflows, JobInfo, Record, Workflow,
};
pub use reconcile::{reconcile, workflow_fires, CheckEntry, Producer};
pub use report::{build_report, render_json, render_markdown, FORMAT};
