//! The reconciliation, mirroring the Python reconciliation
//! module obligation by obligation. Branch filter patterns are
//! read through the same translation into matching parts the
//! Python reading makes, a bracketed range that runs backwards
//! standing as the refusal the port contract states where the
//! Python command dies on it.

use std::collections::HashSet;

use crate::dates::date_text_of_instant;
use crate::errors::StillgateError;
use crate::ingest::{History, JobInfo, Record, RequiredCheck, Workflow, GITHUB_ACTIONS_APP_ID};
use crate::jsonvalue::JsonValue;
use crate::pytext::PyText;
use crate::yaml::python_str;
use crate::yamlvalue::{key_to_value, YamlValue};

pub const NOTE_PATH_FILTERED: &str = "path filtered trigger";
pub const NOTE_IF_CONDITION: &str = "job carries an if condition";
pub const NOTE_EXTERNAL_STATUS: &str = "external status check";
pub const APP_PINNED_NOTE_PREFIX: &str = "app pinned check (integration_id ";

pub fn app_pinned_note(integration_id: i64) -> String {
    format!("{APP_PINNED_NOTE_PREFIX}{integration_id})")
}

const RAN_CONCLUSIONS: [&str; 5] = ["success", "failure", "cancelled", "timed_out", "neutral"];
const CHECK_RUN_RAN_CONCLUSIONS: [&str; 6] = [
    "success",
    "failure",
    "cancelled",
    "timed_out",
    "neutral",
    "action_required",
];
const STATUS_TERMINAL_STATES: [&str; 3] = ["success", "failure", "error"];
const BRANCH_EVENTS: [&str; 4] = ["push", "pull_request", "pull_request_target", "merge_group"];

/// One producer of a required context, as the report carries it.
#[derive(Debug, Clone)]
pub struct Producer {
    pub workflow: PyText,
    pub file: PyText,
    pub job: String,
    pub job_name: String,
}

/// One reconciled entry per required context.
#[derive(Debug, Clone)]
pub struct CheckEntry {
    pub context: String,
    pub status: String,
    pub producers: Vec<Producer>,
    pub last_run_date: Option<String>,
    pub notes: Vec<String>,
}

struct ProducerFlags {
    workflow: PyText,
    file: PyText,
    job: String,
    job_name: String,
    filtered_only: bool,
    has_if: bool,
}

// ----------------------------------------------------------------
// Branch filter patterns
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum AtomKind {
    Lit(char),
    Class(Vec<(char, char)>),
    StarSlash,
    StarAny,
}

#[derive(Debug, Clone, PartialEq)]
enum Quant {
    One,
    Question,
    Plus,
    Star,
    StarLazy,
    StarPossessive,
}

#[derive(Debug, Clone)]
struct Atom {
    kind: AtomKind,
    quant: Quant,
}

/// Compile one filter pattern into its matching atoms, under
/// the translation the Python reading makes. A bracketed range
/// that runs backwards refuses, naming the pattern.
fn compile_pattern(pattern: &str) -> Result<Vec<Atom>, StillgateError> {
    let invalid = || {
        StillgateError::new(format!(
            "branch pattern {pattern} is not a valid filter pattern"
        ))
    };
    let chars: Vec<char> = pattern.chars().collect();
    let mut atoms: Vec<Atom> = Vec::new();
    let mut quantified = false;
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '\\' && index + 1 < chars.len() {
            atoms.push(Atom {
                kind: AtomKind::Lit(chars[index + 1]),
                quant: Quant::One,
            });
            quantified = false;
            index += 2;
        } else if ch == '*' {
            if index + 1 < chars.len() && chars[index + 1] == '*' {
                atoms.push(Atom {
                    kind: AtomKind::StarAny,
                    quant: Quant::Star,
                });
                index += 2;
            } else {
                atoms.push(Atom {
                    kind: AtomKind::StarSlash,
                    quant: Quant::Star,
                });
                index += 1;
            }
            quantified = false;
        } else if ch == '?' || ch == '+' {
            if !atoms.is_empty() && !quantified {
                let last = atoms.last_mut().expect("atom");
                last.quant = match (&last.kind, ch) {
                    (AtomKind::StarSlash, '?') | (AtomKind::StarAny, '?') => Quant::StarLazy,
                    (AtomKind::StarSlash, '+') | (AtomKind::StarAny, '+') => Quant::StarPossessive,
                    (_, '?') => Quant::Question,
                    (_, '+') => Quant::Plus,
                    _ => unreachable!(),
                };
                quantified = true;
            } else {
                atoms.push(Atom {
                    kind: AtomKind::Lit(ch),
                    quant: Quant::One,
                });
                quantified = false;
            }
            index += 1;
        } else if ch == '[' {
            let closing = chars[index + 1..]
                .iter()
                .position(|standing| *standing == ']')
                .map(|offset| index + 1 + offset);
            match closing {
                Some(close) if close > index + 1 => {
                    let inner = &chars[index + 1..close];
                    let mut ranges: Vec<(char, char)> = Vec::new();
                    let mut item = 0;
                    while item < inner.len() {
                        let start = inner[item];
                        if item + 1 < inner.len()
                            && inner[item + 1] == '-'
                            && item + 2 < inner.len()
                        {
                            let end = inner[item + 2];
                            if end < start {
                                return Err(invalid());
                            }
                            ranges.push((start, end));
                            item += 3;
                        } else {
                            ranges.push((start, start));
                            item += 1;
                        }
                    }
                    atoms.push(Atom {
                        kind: AtomKind::Class(ranges),
                        quant: Quant::One,
                    });
                    quantified = false;
                    index = close + 1;
                }
                _ => {
                    atoms.push(Atom {
                        kind: AtomKind::Lit('['),
                        quant: Quant::One,
                    });
                    quantified = false;
                    index += 1;
                }
            }
        } else {
            atoms.push(Atom {
                kind: AtomKind::Lit(ch),
                quant: Quant::One,
            });
            quantified = false;
            index += 1;
        }
    }
    Ok(atoms)
}

/// Whether one atom takes one point of the name. The name
/// stands in points, because the branch word off the command
/// line can carry a point no character stands for, and the
/// pattern atoms compare against the point itself.
fn atom_matches(kind: &AtomKind, point: u32) -> bool {
    match kind {
        AtomKind::Lit(expected) => u32::from(*expected) == point,
        AtomKind::Class(ranges) => ranges
            .iter()
            .any(|(low, high)| u32::from(*low) <= point && point <= u32::from(*high)),
        AtomKind::StarSlash => point != u32::from('/'),
        // The double star translates to the dot of the pattern
        // engine, and the dot never matches a line break, while
        // the single star class is a negated class and does.
        AtomKind::StarAny => point != u32::from('\n'),
    }
}

fn star_predicate(kind: &AtomKind, point: u32) -> bool {
    match kind {
        AtomKind::StarSlash => point != u32::from('/'),
        AtomKind::StarAny => point != u32::from('\n'),
        _ => true,
    }
}

fn match_from(
    atoms: &[Atom],
    points: &[u32],
    atom_index: usize,
    char_index: usize,
    seen: &mut HashSet<(usize, usize)>,
) -> bool {
    if atom_index == atoms.len() {
        return char_index == points.len();
    }
    if !seen.insert((atom_index, char_index)) {
        return false;
    }
    let atom = &atoms[atom_index];
    match atom.quant {
        Quant::One => {
            char_index < points.len()
                && atom_matches(&atom.kind, points[char_index])
                && match_from(atoms, points, atom_index + 1, char_index + 1, seen)
        }
        Quant::Question => {
            (char_index < points.len()
                && atom_matches(&atom.kind, points[char_index])
                && match_from(atoms, points, atom_index + 1, char_index + 1, seen))
                || match_from(atoms, points, atom_index + 1, char_index, seen)
        }
        Quant::Plus => {
            char_index < points.len()
                && atom_matches(&atom.kind, points[char_index])
                && (match_from(atoms, points, atom_index, char_index + 1, seen)
                    || match_from(atoms, points, atom_index + 1, char_index + 1, seen))
        }
        Quant::Star | Quant::StarLazy => {
            let mut end = char_index;
            loop {
                if match_from(atoms, points, atom_index + 1, end, seen) {
                    return true;
                }
                if end < points.len() && star_predicate(&atom.kind, points[end]) {
                    end += 1;
                } else {
                    return false;
                }
            }
        }
        Quant::StarPossessive => {
            let mut end = char_index;
            while end < points.len() && star_predicate(&atom.kind, points[end]) {
                end += 1;
            }
            match_from(atoms, points, atom_index + 1, end, seen)
        }
    }
}

fn pattern_matches(pattern: &str, name: &[u32]) -> Result<bool, StillgateError> {
    let atoms = compile_pattern(pattern)?;
    let mut seen = HashSet::new();
    Ok(match_from(&atoms, name, 0, 0, &mut seen))
}

/// Whether a pattern list claims a name, its patterns applied
/// in the order the file writes them so the last matching
/// pattern decides.
fn pattern_list_claims(patterns: &[String], name: &[u32]) -> Result<bool, StillgateError> {
    let mut claimed = false;
    for pattern in patterns {
        if let Some(stripped) = pattern.strip_prefix('!') {
            if pattern_matches(stripped, name)? {
                claimed = false;
            }
        } else if pattern_matches(pattern, name)? {
            claimed = true;
        }
    }
    Ok(claimed)
}

/// The patterns one branch filter key carries, or None when
/// the key stands absent or null.
fn filter_patterns(config: &YamlValue, key: &str) -> Option<Vec<String>> {
    let value = config.get_text(key)?;
    match value {
        YamlValue::Null => None,
        YamlValue::List(items) => Some(items.iter().map(python_str).collect()),
        other => Some(vec![python_str(other)]),
    }
}

fn branch_admitted(config: &YamlValue, branch: &PyText) -> Result<bool, StillgateError> {
    if let Some(branches) = filter_patterns(config, "branches") {
        if !pattern_list_claims(&branches, branch.points())? {
            return Ok(false);
        }
    }
    if let Some(ignore) = filter_patterns(config, "branches-ignore") {
        if pattern_list_claims(&ignore, branch.points())? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Trigger events mapped to their config values, from any
/// trigger form, the event names in their string form.
fn event_configs(triggers: &YamlValue) -> Vec<(String, YamlValue)> {
    let empty = || YamlValue::Mapping(Vec::new());
    let mut configs: Vec<(String, YamlValue)> = Vec::new();
    let mut insert = |name: String, config: YamlValue| match configs
        .iter_mut()
        .find(|(standing, _)| *standing == name)
    {
        Some((_, standing)) => *standing = config,
        None => configs.push((name, config)),
    };
    match triggers {
        YamlValue::Text(text) => insert(text.clone(), empty()),
        YamlValue::List(items) => {
            for item in items {
                insert(python_str(item), empty());
            }
        }
        YamlValue::Mapping(pairs) => {
            for (key, config) in pairs {
                let config = if config.is_mapping() {
                    config.clone()
                } else {
                    empty()
                };
                insert(python_str(&key_to_value(key)), config);
            }
        }
        _ => {}
    }
    configs
}

/// Whether the workflow can fire for the branch, and whether
/// it fires for the branch only through path filtered events.
pub fn workflow_fires(
    workflow: &Workflow,
    branch: &PyText,
) -> Result<(bool, bool), StillgateError> {
    let configs = event_configs(&workflow.triggers);
    let mut fires = false;
    let mut unfiltered = false;
    for event in BRANCH_EVENTS {
        let Some((_, config)) = configs.iter().find(|(name, _)| name == event) else {
            continue;
        };
        if !branch_admitted(config, branch)? {
            continue;
        }
        fires = true;
        if config.get_text("paths").is_none() && config.get_text("paths-ignore").is_none() {
            unfiltered = true;
        }
    }
    Ok((fires, fires && !unfiltered))
}

/// The check names one job produces, as bare and workflow form
/// pairs, one pair per matrix combination. The forms stand in
/// points because the workflow name they build on can carry a
/// point off the file name bytes.
fn job_forms(workflow_name: &PyText, job: &JobInfo) -> Vec<(PyText, PyText)> {
    let display = PyText::from_plain(&job.job_name);
    let form = |bare: PyText| {
        let mut full = workflow_name.clone();
        full.push_str(" / ");
        full.push_text(&bare);
        (bare, full)
    };
    match &job.combinations {
        None => vec![form(display)],
        Some(combinations) => combinations
            .iter()
            .map(|suffix| {
                let mut bare = display.clone();
                bare.push_str(" (");
                bare.push_str(suffix);
                bare.push_str(")");
                form(bare)
            })
            .collect(),
    }
}

fn record_ran(record: &Record) -> bool {
    record.status.is_text("completed")
        && RAN_CONCLUSIONS
            .iter()
            .any(|word| record.conclusion.is_text(word))
}

fn record_skipped(record: &Record) -> bool {
    record.status.is_text("completed") && record.conclusion.is_text("skipped")
}

fn latest_date(stamps: &[i128]) -> Option<String> {
    stamps
        .iter()
        .max()
        .map(|latest| date_text_of_instant(*latest))
}

fn last_run_date(ran_records: &[&Record]) -> Option<String> {
    let finishing: Vec<i128> = ran_records
        .iter()
        .filter_map(|record| record.completed_at.or(record.started_at))
        .collect();
    latest_date(&finishing)
}

fn reconcile_app_pinned(context: &str, integration_id: i64, history: &History) -> CheckEntry {
    let matching: Vec<_> = history
        .check_runs
        .iter()
        .filter(|cr| cr.name == context && cr.app_id == Some(integration_id))
        .collect();
    let ran_stamps: Vec<i128> = matching
        .iter()
        .filter(|cr| {
            cr.status.is_text("completed")
                && CHECK_RUN_RAN_CONCLUSIONS
                    .iter()
                    .any(|word| cr.conclusion.is_text(word))
        })
        .filter_map(|cr| cr.completed_at.or(cr.started_at))
        .collect();
    let has_skipped = matching
        .iter()
        .any(|cr| cr.status.is_text("completed") && cr.conclusion.is_text("skipped"));
    let (status, last_run_date) = if !ran_stamps.is_empty() {
        ("alive", latest_date(&ran_stamps))
    } else if has_skipped {
        ("skipped_only", None)
    } else {
        ("never_run", None)
    };
    CheckEntry {
        context: context.to_string(),
        status: status.to_string(),
        producers: Vec::new(),
        last_run_date,
        notes: vec![app_pinned_note(integration_id)],
    }
}

fn try_external_unpinned(context: &str, history: &History) -> Option<CheckEntry> {
    let ext_runs: Vec<_> = history
        .check_runs
        .iter()
        .filter(|cr| cr.name == context && cr.app_id != Some(GITHUB_ACTIONS_APP_ID))
        .collect();
    let ext_statuses: Vec<_> = history
        .statuses
        .iter()
        .filter(|st| st.context == context)
        .collect();
    if ext_runs.is_empty() && ext_statuses.is_empty() {
        return None;
    }
    let mut ran_stamps: Vec<i128> = ext_runs
        .iter()
        .filter(|cr| {
            cr.status.is_text("completed")
                && CHECK_RUN_RAN_CONCLUSIONS
                    .iter()
                    .any(|word| cr.conclusion.is_text(word))
        })
        .filter_map(|cr| cr.completed_at.or(cr.started_at))
        .collect();
    for st in &ext_statuses {
        if STATUS_TERMINAL_STATES.contains(&st.state.as_str()) {
            if let Some(stamp) = st.updated_at.or(st.created_at) {
                ran_stamps.push(stamp);
            }
        }
    }
    let has_skipped = ext_runs
        .iter()
        .any(|cr| cr.status.is_text("completed") && cr.conclusion.is_text("skipped"));
    let (status, last_run_date) = if !ran_stamps.is_empty() {
        ("alive", latest_date(&ran_stamps))
    } else if has_skipped {
        ("skipped_only", None)
    } else {
        ("never_run", None)
    };
    Some(CheckEntry {
        context: context.to_string(),
        status: status.to_string(),
        producers: Vec::new(),
        last_run_date,
        notes: vec![NOTE_EXTERNAL_STATUS.to_string()],
    })
}

/// Reconcile required checks (including optional GitHub App `integration_id`
/// pins) against firing workflows and full execution history (`jobs`,
/// `check_runs`, and `statuses`).
pub fn reconcile_full(
    checks: &[RequiredCheck],
    workflows: &[Workflow],
    history: &History,
    branch: &PyText,
) -> Result<Vec<CheckEntry>, StillgateError> {
    let mut firing: Vec<(&Workflow, bool)> = Vec::new();
    for workflow in workflows {
        let (fires, filtered_only) = workflow_fires(workflow, branch)?;
        if fires {
            firing.push((workflow, filtered_only));
        }
    }
    let mut entries = Vec::with_capacity(checks.len());
    for req_check in checks {
        let context = &req_check.context;
        if let Some(app_id) = req_check
            .integration_id
            .filter(|id| *id != GITHUB_ACTIONS_APP_ID)
        {
            entries.push(reconcile_app_pinned(context, app_id, history));
            continue;
        }
        let mut producers: Vec<ProducerFlags> = Vec::new();
        let mut vouched: Vec<(PyText, Vec<PyText>)> = Vec::new();
        for (workflow, filtered_only) in &firing {
            let mut job_keys: Vec<&String> = workflow.jobs.iter().map(|(key, _)| key).collect();
            job_keys.sort();
            for job_key in job_keys {
                let job = &workflow
                    .jobs
                    .iter()
                    .find(|(key, _)| key == job_key)
                    .expect("job")
                    .1;
                for (bare, full) in job_forms(&workflow.workflow, job) {
                    if bare.equals_str(context) || full.equals_str(context) {
                        producers.push(ProducerFlags {
                            workflow: workflow.workflow.clone(),
                            file: workflow.file.clone(),
                            job: job.job.clone(),
                            job_name: job.job_name.clone(),
                            filtered_only: *filtered_only,
                            has_if: job.has_if,
                        });
                        vouched.push((workflow.workflow.clone(), vec![bare, full]));
                        break;
                    }
                }
            }
        }
        producers.sort_by(|a, b| (&a.file, &a.job).cmp(&(&b.file, &b.job)));
        if producers.is_empty() && req_check.integration_id.is_none() {
            if let Some(external_entry) = try_external_unpinned(context, history) {
                entries.push(external_entry);
                continue;
            }
        }
        let matched: Vec<&Record> = history
            .jobs
            .iter()
            .filter(|record| {
                vouched.iter().any(|(workflow_name, names)| {
                    let workflow_matches = match &record.workflow_name {
                        JsonValue::Text(text) => workflow_name.equals_str(text),
                        _ => false,
                    };
                    workflow_matches && names.iter().any(|name| name.equals_str(&record.name))
                })
            })
            .collect();
        let ran: Vec<&Record> = matched
            .iter()
            .filter(|record| record_ran(record))
            .cloned()
            .collect();
        let skipped: Vec<&Record> = matched
            .iter()
            .filter(|record| record_skipped(record))
            .cloned()
            .collect();
        let status = if producers.is_empty() {
            "no_producer"
        } else if !ran.is_empty() {
            "alive"
        } else if !skipped.is_empty() {
            "skipped_only"
        } else {
            "never_run"
        };
        let last = if !producers.is_empty() {
            last_run_date(&ran)
        } else {
            let tail = match context.rfind(" / ") {
                Some(index) => &context[index + 3..],
                None => context.as_str(),
            };
            let loose: Vec<&Record> = history
                .jobs
                .iter()
                .filter(|record| {
                    (record.name == *context || record.name == tail) && record_ran(record)
                })
                .collect();
            last_run_date(&loose)
        };
        let mut notes = Vec::new();
        if status == "never_run"
            && !producers.is_empty()
            && producers.iter().all(|producer| producer.filtered_only)
        {
            notes.push(NOTE_PATH_FILTERED.to_string());
        }
        if producers.iter().any(|producer| producer.has_if) {
            notes.push(NOTE_IF_CONDITION.to_string());
        }
        entries.push(CheckEntry {
            context: context.clone(),
            status: status.to_string(),
            producers: producers
                .into_iter()
                .map(|producer| Producer {
                    workflow: producer.workflow,
                    file: producer.file,
                    job: producer.job,
                    job_name: producer.job_name,
                })
                .collect(),
            last_run_date: last,
            notes,
        });
    }
    Ok(entries)
}

/// One reconciled entry per required context, in protection
/// order.
pub fn reconcile(
    contexts: &[String],
    workflows: &[Workflow],
    records: &[Record],
    branch: &PyText,
) -> Result<Vec<CheckEntry>, StillgateError> {
    let checks: Vec<RequiredCheck> = contexts
        .iter()
        .map(|context| RequiredCheck {
            context: context.clone(),
            integration_id: None,
        })
        .collect();
    let history = History {
        jobs: records.to_vec(),
        check_runs: Vec::new(),
        statuses: Vec::new(),
    };
    reconcile_full(&checks, workflows, &history, branch)
}
