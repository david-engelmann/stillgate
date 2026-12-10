//! Ingestion of the three local inputs, mirroring the Python
//! ingestion module obligation by obligation, the duplicate key
//! refusal of R2-1 standing at the two JSON doors, widened under
//! PORT29 for app_id / integration_id pins, check_runs and statuses
//! external history, offline --repos manifests, and pure in-memory
//! parsing for wasm32 targets.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::dates::{date_text_of_instant, parse_timestamp_micros};
use crate::errors::StillgateError;
use crate::jsonvalue::{parse_json_refusing, refusal_message, JsonValue};
use crate::pytext::{path_text, PyText};
use crate::yaml::{parse_yaml, python_str};
use crate::yamlvalue::{key_to_value, YamlKey, YamlValue};

/// Well-known GitHub App ID for GitHub Actions.
pub const GITHUB_ACTIONS_APP_ID: i64 = 15368;

/// One required status check context with its optional GitHub App pin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequiredCheck {
    pub context: String,
    pub integration_id: Option<i64>,
}

/// One workflow job, as the reconciliation reads it.
#[derive(Debug, Clone)]
pub struct JobInfo {
    pub job: String,
    pub job_name: String,
    pub has_if: bool,
    pub combinations: Option<Vec<String>>,
}

/// One workflow definition. The workflow name and the file
/// name stand in the runtime point form, because a file name
/// off the disk is a run of bytes the runtime decodes with its
/// escape standing, and the name fallback is read off it.
#[derive(Debug, Clone)]
pub struct Workflow {
    pub workflow: PyText,
    pub file: PyText,
    pub triggers: YamlValue,
    /// The jobs keyed by the string form of their identifiers,
    /// in file order.
    pub jobs: Vec<(String, JobInfo)>,
}

/// One execution history record from GitHub Actions job listings.
#[derive(Debug, Clone)]
pub struct Record {
    pub name: String,
    pub workflow_name: JsonValue,
    pub status: JsonValue,
    pub conclusion: JsonValue,
    pub started_at: Option<i128>,
    pub completed_at: Option<i128>,
}

/// One GitHub Check Run record from the commits check-runs API.
#[derive(Debug, Clone)]
pub struct CheckRunRecord {
    pub name: String,
    pub app_id: Option<i64>,
    pub app_name: Option<String>,
    pub status: JsonValue,
    pub conclusion: JsonValue,
    pub started_at: Option<i128>,
    pub completed_at: Option<i128>,
}

/// One GitHub Commit Status record from the commits status API.
#[derive(Debug, Clone)]
pub struct CommitStatusRecord {
    pub context: String,
    pub state: String,
    pub created_at: Option<i128>,
    pub updated_at: Option<i128>,
}

/// Combined execution history across workflow jobs, check runs, and commit statuses.
#[derive(Debug, Clone, Default)]
pub struct History {
    pub jobs: Vec<Record>,
    pub check_runs: Vec<CheckRunRecord>,
    pub statuses: Vec<CommitStatusRecord>,
}

/// One repository entry inside an offline `--repos` manifest.
#[derive(Debug, Clone)]
pub struct ManifestEntry {
    pub repo: String,
    pub branch: PyText,
    pub protection: PathBuf,
    pub workflows: PathBuf,
    pub history: PathBuf,
}

fn parse_json_str(text: &str, label: &str, shown: &str) -> Result<JsonValue, StillgateError> {
    parse_json_refusing(text, label, shown)
        .map_err(|failure| StillgateError::new(refusal_message(&failure, label, shown)))
}

fn read_utf8_input(path: &Path, label: &str) -> Result<(String, String), StillgateError> {
    let shown = path_text(path);
    let bytes = std::fs::read(path)
        .map_err(|_| StillgateError::new(format!("{label} cannot be read at {shown}")))?;
    let text = String::from_utf8(bytes)
        .map_err(|_| StillgateError::new(format!("{label} at {shown} is not valid JSON")))?;
    Ok((text, shown))
}

fn enforcement_is_active(object: &JsonValue) -> bool {
    match object.get("enforcement") {
        None => true,
        Some(JsonValue::Text(mode)) => mode == "active",
        Some(_) => false,
    }
}

fn parse_optional_integration_id(
    entry: &JsonValue,
    shown: &str,
) -> Result<Option<i64>, StillgateError> {
    let raw = match entry.get("integration_id") {
        Some(value) if !matches!(value, JsonValue::Null) => Some(value),
        _ => match entry.get("app_id") {
            Some(value) if !matches!(value, JsonValue::Null) => Some(value),
            _ => None,
        },
    };
    match raw {
        None => Ok(None),
        Some(JsonValue::Int(id)) => {
            if *id <= 0 {
                Ok(None)
            } else {
                Ok(Some(*id))
            }
        }
        Some(_) => Err(StillgateError::new(format!(
            "protection export at {shown} carries an integration_id that is not an integer"
        ))),
    }
}

fn collect_classic_protection_checks(
    required: &JsonValue,
    shown: &str,
    checks_out: &mut Vec<RequiredCheck>,
) -> Result<(), StillgateError> {
    let no_checks_error = || {
        StillgateError::new(format!(
            "protection export at {shown} carries no required status checks"
        ))
    };
    let list_error = || {
        StillgateError::new(format!(
            "protection export at {shown} carries a checks value that is not a list"
        ))
    };
    let context_error = || {
        StillgateError::new(format!(
            "protection export at {shown} carries a context that is not a non empty string"
        ))
    };
    if !required.is_object() {
        return Err(no_checks_error());
    }
    let checks = required.get("checks").cloned();
    if let Some(checks_value) = &checks {
        if !matches!(checks_value, JsonValue::Null) && checks_value.as_list().is_none() {
            return Err(list_error());
        }
    }
    match &checks {
        Some(JsonValue::List(entries)) if !entries.is_empty() => {
            for entry in entries {
                let context = match entry.get("context") {
                    Some(JsonValue::Text(text)) if !text.is_empty() => text.clone(),
                    _ => return Err(context_error()),
                };
                let integration_id = parse_optional_integration_id(entry, shown)?;
                checks_out.push(RequiredCheck {
                    context,
                    integration_id,
                });
            }
        }
        _ => {
            if let Some(JsonValue::List(legacy)) = required.get("contexts") {
                for context in legacy {
                    match context {
                        JsonValue::Text(text) if !text.is_empty() => {
                            checks_out.push(RequiredCheck {
                                context: text.clone(),
                                integration_id: None,
                            });
                        }
                        _ => return Err(context_error()),
                    }
                }
            }
        }
    }
    Ok(())
}

fn collect_rule_object_checks(
    rule: &JsonValue,
    shown: &str,
    checks_out: &mut Vec<RequiredCheck>,
) -> Result<(), StillgateError> {
    if !enforcement_is_active(rule) {
        return Ok(());
    }
    if !matches!(
        rule.get("type"),
        Some(JsonValue::Text(kind)) if kind == "required_status_checks"
    ) {
        return Ok(());
    }
    let list_error = || {
        StillgateError::new(format!(
            "protection export at {shown} carries a checks value that is not a list"
        ))
    };
    let context_error = || {
        StillgateError::new(format!(
            "protection export at {shown} carries a context that is not a non empty string"
        ))
    };
    let Some(params) = rule.get("parameters").filter(|v| v.is_object()) else {
        return Err(list_error());
    };
    let Some(JsonValue::List(entries)) = params.get("required_status_checks") else {
        return Err(list_error());
    };
    for entry in entries {
        let context = match entry.get("context") {
            Some(JsonValue::Text(text)) if !text.is_empty() => text.clone(),
            _ => return Err(context_error()),
        };
        let integration_id = parse_optional_integration_id(entry, shown)?;
        checks_out.push(RequiredCheck {
            context,
            integration_id,
        });
    }
    Ok(())
}

fn deduplicate_required_checks(raw: Vec<RequiredCheck>) -> Vec<RequiredCheck> {
    let mut seen: Vec<RequiredCheck> = Vec::new();
    for item in raw {
        if let Some(pos) = seen.iter().position(|s| s.context == item.context) {
            match (seen[pos].integration_id, item.integration_id) {
                (None, Some(id)) => {
                    let exact_already = seen
                        .iter()
                        .any(|s| s.context == item.context && s.integration_id == Some(id));
                    if !exact_already {
                        seen[pos].integration_id = Some(id);
                    }
                }
                (Some(existing_id), Some(id))
                    if existing_id != id
                        && !seen
                            .iter()
                            .any(|s| s.context == item.context && s.integration_id == Some(id)) =>
                {
                    seen.push(item);
                }
                _ => {}
            }
        } else {
            seen.push(item);
        }
    }
    seen
}

/// Parse required status checks and their optional GitHub App `integration_id`
/// pins from a JSON string without touching disk.
pub fn parse_protection_checks_str(
    text: &str,
    shown: &str,
) -> Result<Vec<RequiredCheck>, StillgateError> {
    let data = parse_json_str(text, "protection export", shown)?;
    let no_checks_error = || {
        StillgateError::new(format!(
            "protection export at {shown} carries no required status checks"
        ))
    };
    let mut raw: Vec<RequiredCheck> = Vec::new();
    if let Some(required) = data.get("required_status_checks") {
        collect_classic_protection_checks(required, shown, &mut raw)?;
    } else if data.is_object() {
        if !enforcement_is_active(&data) {
            return Err(no_checks_error());
        }
        let Some(JsonValue::List(rules)) = data.get("rules") else {
            return Err(no_checks_error());
        };
        for rule in rules {
            if !rule.is_object() {
                return Err(no_checks_error());
            }
            collect_rule_object_checks(rule, shown, &mut raw)?;
        }
    } else if let JsonValue::List(items) = &data {
        for item in items {
            if !item.is_object() {
                return Err(no_checks_error());
            }
            if let Some(required) = item.get("required_status_checks") {
                if !matches!(required, JsonValue::Null) {
                    collect_classic_protection_checks(required, shown, &mut raw)?;
                }
                continue;
            }
            if !enforcement_is_active(item) {
                continue;
            }
            if let Some(rules_val) = item.get("rules") {
                let JsonValue::List(rules) = rules_val else {
                    return Err(no_checks_error());
                };
                for rule in rules {
                    if !rule.is_object() {
                        return Err(no_checks_error());
                    }
                    collect_rule_object_checks(rule, shown, &mut raw)?;
                }
            } else {
                collect_rule_object_checks(item, shown, &mut raw)?;
            }
        }
    } else {
        return Err(no_checks_error());
    }
    if raw.is_empty() {
        return Err(no_checks_error());
    }
    Ok(deduplicate_required_checks(raw))
}

/// Parse deduplicated required context strings from a JSON string without
/// touching disk.
pub fn parse_protection_str(text: &str, shown: &str) -> Result<Vec<String>, StillgateError> {
    let checks = parse_protection_checks_str(text, shown)?;
    let mut seen: Vec<String> = Vec::new();
    for check in checks {
        if !seen.contains(&check.context) {
            seen.push(check.context);
        }
    }
    Ok(seen)
}

/// Load required status checks together with their optional GitHub App
/// `integration_id` pins from a local JSON export.
pub fn load_protection_checks(path: &Path) -> Result<Vec<RequiredCheck>, StillgateError> {
    let (text, shown) = read_utf8_input(path, "protection export")?;
    parse_protection_checks_str(&text, &shown)
}

/// The required status check contexts of one branch, in file
/// order, deduplicated at their first standing. Accepts classic
/// branch protection objects, GitHub branch-rules arrays, single
/// or arrayed Repository Rulesets exports, and combined arrays
/// mixing classic protection and rulesets. Callers supply an
/// export already scoped to the audited branch, such as
/// `repos/{owner}/{repo}/rules/branches/{branch}` or branch-scoped
/// ruleset objects, because `conditions.ref_name` patterns are not
/// evaluated here.
pub fn load_protection(path: &Path) -> Result<Vec<String>, StillgateError> {
    let checks = load_protection_checks(path)?;
    let mut seen: Vec<String> = Vec::new();
    for check in checks {
        if !seen.contains(&check.context) {
            seen.push(check.context);
        }
    }
    Ok(seen)
}

fn trigger_block(data: &YamlValue) -> YamlValue {
    // The YAML parser hands the unquoted on key back as the
    // boolean true, and the string form is asked for first.
    if let Some(value) = data.get_text("on") {
        return value.clone();
    }
    data.get_key(&YamlKey::Bool(true))
        .cloned()
        .unwrap_or(YamlValue::Null)
}

/// A matrix value in its plain scalar form, for comparing and
/// rendering, the boolean and null spellings standing lowercase.
fn scalar_text(value: &YamlValue) -> String {
    match value {
        YamlValue::Bool(flag) => {
            if *flag {
                "true".to_string()
            } else {
                "false".to_string()
            }
        }
        YamlValue::Null => "null".to_string(),
        _ => python_str(value),
    }
}

type Combination = Vec<(YamlKey, YamlValue)>;

fn combination_get<'a>(combination: &'a Combination, key: &YamlKey) -> Option<&'a YamlValue> {
    combination
        .iter()
        .find(|(standing, _)| standing == key)
        .map(|(_, value)| value)
}

fn combination_update(combination: &mut Combination, entry: &Combination) {
    for (key, value) in entry {
        match combination.iter_mut().find(|(standing, _)| standing == key) {
            Some((_, standing)) => *standing = value.clone(),
            None => combination.push((key.clone(), value.clone())),
        }
    }
}

fn combination_render(combination: &Combination, axes: &[YamlKey]) -> String {
    let mut ordered: Vec<&YamlKey> = Vec::new();
    for axis in axes {
        if combination_get(combination, axis).is_some() {
            ordered.push(axis);
        }
    }
    for (key, _) in combination {
        if !axes.contains(key) {
            ordered.push(key);
        }
    }
    ordered
        .iter()
        .map(|key| scalar_text(combination_get(combination, key).expect("key stands")))
        .collect::<Vec<String>>()
        .join(", ")
}

/// The combination strings the job strategy matrix generates,
/// or None when the job carries no matrix.
fn matrix_combinations(spec: &YamlValue) -> Option<Vec<String>> {
    let strategy = spec.get_text("strategy")?;
    strategy.as_mapping()?;
    let matrix = strategy.get_text("matrix")?;
    let matrix_pairs = matrix.as_mapping()?;
    let axes: Vec<YamlKey> = matrix_pairs
        .iter()
        .map(|(key, _)| key.clone())
        .filter(|key| {
            *key != YamlKey::Text("include".to_string())
                && *key != YamlKey::Text("exclude".to_string())
        })
        .collect();
    let dict_entries = |key: &str| -> Vec<Combination> {
        match matrix.get_text(key) {
            Some(YamlValue::List(items)) => items
                .iter()
                .filter_map(|item| item.as_mapping().cloned())
                .collect(),
            _ => Vec::new(),
        }
    };
    let includes = dict_entries("include");
    let excludes = dict_entries("exclude");
    let mut combinations: Vec<Combination>;
    if axes.is_empty() {
        combinations = includes.clone();
    } else {
        let mut originals: Vec<Combination> = vec![Vec::new()];
        for axis in &axes {
            let axis_value = matrix.get_key(axis).cloned().unwrap_or(YamlValue::Null);
            let pool: Vec<YamlValue> = match &axis_value {
                YamlValue::List(items) => items.clone(),
                other => vec![other.clone()],
            };
            let mut next: Vec<Combination> = Vec::new();
            for prefix in &originals {
                for value in &pool {
                    let mut grown = prefix.clone();
                    grown.push((axis.clone(), value.clone()));
                    next.push(grown);
                }
            }
            originals = next;
        }
        combinations = originals.clone();
        for entry in &includes {
            let mut merged = false;
            for (position, original) in originals.iter().enumerate() {
                let overwrites =
                    entry
                        .iter()
                        .any(|(key, value)| match combination_get(original, key) {
                            Some(standing) => scalar_text(standing) != scalar_text(value),
                            None => false,
                        });
                if !overwrites {
                    combination_update(&mut combinations[position], entry);
                    merged = true;
                }
            }
            if !merged {
                combinations.push(entry.clone());
            }
        }
    }
    let mut kept = Vec::new();
    for combination in &combinations {
        let excluded = excludes.iter().any(|entry| {
            entry
                .iter()
                .all(|(key, value)| match combination_get(combination, key) {
                    Some(standing) => scalar_text(standing) == scalar_text(value),
                    None => false,
                })
        });
        if !excluded {
            kept.push(combination_render(combination, &axes));
        }
    }
    Some(kept)
}

/// The suffix of a file name as the Python path reading takes
/// it, the part from its last dot where that dot does not open
/// the name. The name is a run of bytes off the disk, and the
/// dot the reading looks for is a byte, so the reading runs on
/// the bytes.
fn python_suffix(name: &[u8]) -> &[u8] {
    match name.iter().rposition(|byte| *byte == b'.') {
        Some(index) if index > 0 => &name[index..],
        _ => &[],
    }
}

/// The stem of a file name as the Python path reading takes
/// it, the name with its suffix cut.
fn python_stem(name: &[u8]) -> &[u8] {
    let suffix = python_suffix(name);
    &name[..name.len() - suffix.len()]
}

#[cfg(unix)]
fn os_string_from_bytes(bytes: Vec<u8>) -> OsString {
    use std::os::unix::ffi::OsStringExt;
    OsString::from_vec(bytes)
}

#[cfg(not(unix))]
fn os_string_from_bytes(bytes: Vec<u8>) -> OsString {
    OsString::from(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(unix)]
fn name_bytes(name: &OsString) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    name.as_os_str().as_bytes().to_vec()
}

#[cfg(not(unix))]
fn name_bytes(name: &OsString) -> Vec<u8> {
    name.to_string_lossy().into_owned().into_bytes()
}

/// The folder word as the runtime path reading normalises it.
/// Empty segments and dot segments fall away, a leading slash
/// stands, a doubled leading slash stands as the root, the
/// parent word stands as a segment, and a word with nothing
/// left stands as the dot.
fn normalised_folder(word: &PyText) -> PyText {
    let slash = u32::from('/');
    let points = word.points();
    let mut slashes = 0;
    while slashes < points.len() && points[slashes] == slash {
        slashes += 1;
    }
    let mut out = PyText::new();
    if slashes == 2 {
        out.push_str("//");
    } else if slashes >= 1 {
        out.push_str("/");
    }
    let mut first = true;
    for segment in points.split(|point| *point == slash) {
        if segment.is_empty() || segment == [u32::from('.')] {
            continue;
        }
        if !first {
            out.push_str("/");
        }
        first = false;
        out.push_points(segment);
    }
    if out.is_empty() {
        out.push_str(".");
    }
    out
}

/// The spelling of one member of a folder, the folder word and
/// the member name joined the way the runtime path reading
/// joins them.
fn member_text(folder: &PyText, name: &PyText) -> PyText {
    let mut out = PyText::new();
    if folder.equals_str(".") {
        out.push_text(name);
        return out;
    }
    out.push_text(folder);
    let points = folder.points();
    if points.last() != Some(&u32::from('/')) {
        out.push_str("/");
    }
    out.push_text(name);
    out
}

fn parse_workflow_bytes(
    full: &str,
    bytes_of_name: &[u8],
    bytes: &[u8],
) -> Result<Workflow, StillgateError> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| StillgateError::new(format!("workflow file at {full} does not parse")))?;
    let data = parse_yaml(text)
        .ok_or_else(|| StillgateError::new(format!("workflow file at {full} does not parse")))?;
    if !data.is_mapping() {
        return Err(StillgateError::new(format!(
            "workflow file at {full} is not a mapping"
        )));
    }
    let jobs = data.get_text("jobs");
    let jobs_pairs = match jobs {
        Some(value) => match value.as_mapping() {
            Some(pairs) if !pairs.is_empty() => pairs.clone(),
            _ => {
                return Err(StillgateError::new(format!(
                    "workflow file at {full} carries no jobs"
                )))
            }
        },
        None => {
            return Err(StillgateError::new(format!(
                "workflow file at {full} carries no jobs"
            )))
        }
    };
    let workflow_name = match data.get_text("name") {
        Some(YamlValue::Text(text)) if !text.is_empty() => PyText::from_plain(text),
        _ => PyText::from_bytes(python_stem(bytes_of_name)),
    };
    let mut job_map: Vec<(String, JobInfo)> = Vec::new();
    for (job_key, spec) in &jobs_pairs {
        let job_id_text = python_str(&key_to_value(job_key));
        let spec_map = if spec.is_mapping() {
            spec.clone()
        } else {
            YamlValue::Mapping(Vec::new())
        };
        let display = match spec_map.get_text("name") {
            Some(YamlValue::Text(text)) if !text.is_empty() => text.clone(),
            _ => job_id_text.clone(),
        };
        let has_if =
            matches!(spec_map.get_text("if"), Some(YamlValue::Text(text)) if !text.is_empty());
        let info = JobInfo {
            job: job_id_text.clone(),
            job_name: display,
            has_if,
            combinations: matrix_combinations(&spec_map),
        };
        match job_map
            .iter_mut()
            .find(|(standing, _)| *standing == job_id_text)
        {
            Some((_, standing)) => *standing = info,
            None => job_map.push((job_id_text, info)),
        }
    }
    Ok(Workflow {
        workflow: workflow_name,
        file: PyText::from_bytes(bytes_of_name),
        triggers: trigger_block(&data),
        jobs: job_map,
    })
}

/// Parse workflow YAML definitions from in-memory `(filename, content)` pairs
/// in sorted filename order without touching disk.
pub fn parse_workflows_mem(files: &[(String, String)]) -> Result<Vec<Workflow>, StillgateError> {
    let mut members: Vec<(&str, &str)> = files
        .iter()
        .filter(|(name, _)| {
            let suffix = python_suffix(name.as_bytes());
            suffix == b".yml" || suffix == b".yaml"
        })
        .map(|(name, body)| (name.as_str(), body.as_str()))
        .collect();
    members.sort_by(|a, b| a.0.cmp(b.0));
    let mut workflows = Vec::with_capacity(members.len());
    for (name, body) in members {
        workflows.push(parse_workflow_bytes(
            name,
            name.as_bytes(),
            body.as_bytes(),
        )?);
    }
    Ok(workflows)
}

/// Every workflow definition in a folder, in filename order.
pub fn load_workflows(folder: &Path) -> Result<Vec<Workflow>, StillgateError> {
    let normalised = normalised_folder(&PyText::from_os_str(folder.as_os_str()));
    let folder_shown = normalised.stderr_spelling();
    let folder_error =
        || StillgateError::new(format!("workflows folder cannot be read at {folder_shown}"));
    let folder_path = PathBuf::from(os_string_from_bytes(normalised.stdout_bytes()));
    if !folder_path.is_dir() {
        return Err(folder_error());
    }
    let mut members: Vec<(PyText, PathBuf, Vec<u8>)> = Vec::new();
    let entries = std::fs::read_dir(&folder_path).map_err(|_| folder_error())?;
    for entry in entries {
        let entry = entry.map_err(|_| folder_error())?;
        let raw_name = entry.file_name();
        let bytes_of_name = name_bytes(&raw_name);
        let suffix = python_suffix(&bytes_of_name);
        if suffix != b".yml" && suffix != b".yaml" {
            continue;
        }
        let full = entry.path();
        let is_file = std::fs::metadata(&full)
            .map(|meta| meta.is_file())
            .unwrap_or(false);
        if is_file {
            let member = member_text(&normalised, &PyText::from_bytes(&bytes_of_name));
            members.push((member, full, bytes_of_name));
        }
    }
    members.sort_by(|a, b| a.0.cmp(&b.0));
    let mut workflows = Vec::new();
    for (member, full_path, bytes_of_name) in &members {
        let full = member.stderr_spelling();
        let bytes = std::fs::read(full_path)
            .map_err(|_| StillgateError::new(format!("workflow file cannot be read at {full}")))?;
        workflows.push(parse_workflow_bytes(&full, bytes_of_name, &bytes)?);
    }
    Ok(workflows)
}

/// Read one timestamp field of a history record, a missing or
/// null field reading as no timestamp and any other value that
/// does not read standing as the refusal the caller names.
pub fn parse_timestamp_field(value: Option<&JsonValue>) -> Result<Option<i128>, StillgateError> {
    match value {
        None | Some(JsonValue::Null) => Ok(None),
        Some(JsonValue::Text(text)) => match parse_timestamp_micros(text) {
            Some(instant) => Ok(Some(instant)),
            None => Err(StillgateError::new("timestamp does not parse".to_string())),
        },
        Some(_) => Err(StillgateError::new("timestamp is not a string".to_string())),
    }
}

fn parse_job_records(jobs: &[JsonValue]) -> Result<Vec<Record>, StillgateError> {
    let mut records = Vec::with_capacity(jobs.len());
    for (position, entry) in jobs.iter().enumerate() {
        if !entry.is_object() {
            return Err(StillgateError::new(format!(
                "history record {position} is not a mapping"
            )));
        }
        let name = match entry.get("name") {
            Some(JsonValue::Text(text)) if !text.is_empty() => text.clone(),
            _ => {
                return Err(StillgateError::new(format!(
                    "history record {position} carries a name that is not a non empty string"
                )))
            }
        };
        let started = parse_timestamp_field(entry.get("started_at")).map_err(|_| {
            StillgateError::new(format!(
                "history record {position} carries a timestamp that does not parse"
            ))
        })?;
        let completed = parse_timestamp_field(entry.get("completed_at")).map_err(|_| {
            StillgateError::new(format!(
                "history record {position} carries a timestamp that does not parse"
            ))
        })?;
        let status = entry.get("status").cloned().unwrap_or(JsonValue::Null);
        if status.is_text("completed") && started.is_none() && completed.is_none() {
            return Err(StillgateError::new(format!(
                "history record {position} is completed and carries neither a start nor a completion timestamp"
            )));
        }
        records.push(Record {
            name,
            workflow_name: entry
                .get("workflow_name")
                .cloned()
                .unwrap_or(JsonValue::Null),
            status,
            conclusion: entry.get("conclusion").cloned().unwrap_or(JsonValue::Null),
            started_at: started,
            completed_at: completed,
        });
    }
    Ok(records)
}

fn parse_check_run_records(
    check_runs: &[JsonValue],
) -> Result<Vec<CheckRunRecord>, StillgateError> {
    let mut out = Vec::with_capacity(check_runs.len());
    for (position, entry) in check_runs.iter().enumerate() {
        if !entry.is_object() {
            return Err(StillgateError::new(format!(
                "history check_run {position} is not a mapping"
            )));
        }
        let name = match entry.get("name") {
            Some(JsonValue::Text(text)) if !text.is_empty() => text.clone(),
            _ => {
                return Err(StillgateError::new(format!(
                    "history check_run {position} carries a name that is not a non empty string"
                )))
            }
        };
        let started = parse_timestamp_field(entry.get("started_at")).map_err(|_| {
            StillgateError::new(format!(
                "history check_run {position} carries a timestamp that does not parse"
            ))
        })?;
        let completed = parse_timestamp_field(entry.get("completed_at")).map_err(|_| {
            StillgateError::new(format!(
                "history check_run {position} carries a timestamp that does not parse"
            ))
        })?;
        let status = entry.get("status").cloned().unwrap_or(JsonValue::Null);
        if status.is_text("completed") && started.is_none() && completed.is_none() {
            return Err(StillgateError::new(format!(
                "history check_run {position} is completed and carries neither a start nor a completion timestamp"
            )));
        }
        let mut app_id: Option<i64> = None;
        let mut app_name: Option<String> = None;
        if let Some(app_val) = entry.get("app") {
            if !matches!(app_val, JsonValue::Null) {
                if !app_val.is_object() {
                    return Err(StillgateError::new(format!(
                        "history check_run {position} carries an app field that is not a mapping"
                    )));
                }
                match app_val.get("id") {
                    None | Some(JsonValue::Null) => {}
                    Some(JsonValue::Int(id)) => {
                        if *id > 0 {
                            app_id = Some(*id);
                        }
                    }
                    Some(_) => {
                        return Err(StillgateError::new(format!(
                            "history check_run {position} carries an app id that is not an integer"
                        )))
                    }
                }
                if let Some(JsonValue::Text(slug)) = app_val.get("slug") {
                    if !slug.is_empty() {
                        app_name = Some(slug.clone());
                    }
                } else if let Some(JsonValue::Text(aname)) = app_val.get("name") {
                    if !aname.is_empty() {
                        app_name = Some(aname.clone());
                    }
                }
            }
        }
        if app_id.is_none() {
            for key in ["app_id", "integration_id"] {
                match entry.get(key) {
                    None | Some(JsonValue::Null) => {}
                    Some(JsonValue::Int(id)) => {
                        if *id > 0 {
                            app_id = Some(*id);
                        }
                        break;
                    }
                    Some(_) => {
                        return Err(StillgateError::new(format!(
                            "history check_run {position} carries an app id that is not an integer"
                        )))
                    }
                }
            }
        }
        out.push(CheckRunRecord {
            name,
            app_id,
            app_name,
            status,
            conclusion: entry.get("conclusion").cloned().unwrap_or(JsonValue::Null),
            started_at: started,
            completed_at: completed,
        });
    }
    Ok(out)
}

fn parse_commit_status_records(
    statuses: &[JsonValue],
) -> Result<Vec<CommitStatusRecord>, StillgateError> {
    let mut out = Vec::with_capacity(statuses.len());
    for (position, entry) in statuses.iter().enumerate() {
        if !entry.is_object() {
            return Err(StillgateError::new(format!(
                "history status {position} is not a mapping"
            )));
        }
        let context = match entry.get("context") {
            Some(JsonValue::Text(text)) if !text.is_empty() => text.clone(),
            _ => {
                return Err(StillgateError::new(format!(
                    "history status {position} carries a context that is not a non empty string"
                )))
            }
        };
        let state = match entry.get("state") {
            Some(JsonValue::Text(text))
                if matches!(text.as_str(), "success" | "failure" | "error" | "pending") =>
            {
                text.clone()
            }
            _ => {
                return Err(StillgateError::new(format!(
                    "history status {position} carries an invalid state"
                )))
            }
        };
        let updated = parse_timestamp_field(entry.get("updated_at")).map_err(|_| {
            StillgateError::new(format!(
                "history status {position} carries a timestamp that does not parse"
            ))
        })?;
        let created = parse_timestamp_field(entry.get("created_at")).map_err(|_| {
            StillgateError::new(format!(
                "history status {position} carries a timestamp that does not parse"
            ))
        })?;
        if state != "pending" && created.is_none() && updated.is_none() {
            return Err(StillgateError::new(format!(
                "history status {position} is terminal and carries neither a created nor an updated timestamp"
            )));
        }
        out.push(CommitStatusRecord {
            context,
            state,
            created_at: created,
            updated_at: updated,
        });
    }
    Ok(out)
}

/// Parse execution history (`jobs`, optional `check_runs`, optional `statuses`)
/// from a JSON string without touching disk.
pub fn parse_history_full_str(text: &str, shown: &str) -> Result<History, StillgateError> {
    let data = parse_json_str(text, "history export", shown)?;
    let jobs_val = data.get("jobs");
    let check_runs_val = data.get("check_runs");
    let statuses_val = data.get("statuses");
    if jobs_val.is_none() && check_runs_val.is_none() && statuses_val.is_none() {
        return Err(StillgateError::new(format!(
            "history export at {shown} carries no jobs list"
        )));
    }
    let jobs = match jobs_val {
        None => Vec::new(),
        Some(JsonValue::List(items)) => parse_job_records(items)?,
        Some(_) => {
            return Err(StillgateError::new(format!(
                "history export at {shown} carries no jobs list"
            )))
        }
    };
    let check_runs = match check_runs_val {
        None => Vec::new(),
        Some(JsonValue::List(items)) => parse_check_run_records(items)?,
        Some(_) => {
            return Err(StillgateError::new(format!(
                "history export at {shown} carries a check_runs value that is not a list"
            )))
        }
    };
    let statuses = match statuses_val {
        None => Vec::new(),
        Some(JsonValue::List(items)) => parse_commit_status_records(items)?,
        Some(_) => {
            return Err(StillgateError::new(format!(
                "history export at {shown} carries a statuses value that is not a list"
            )))
        }
    };
    Ok(History {
        jobs,
        check_runs,
        statuses,
    })
}

/// Parse job execution records from a JSON string without touching disk.
pub fn parse_history_str(text: &str, shown: &str) -> Result<Vec<Record>, StillgateError> {
    let data = parse_json_str(text, "history export", shown)?;
    let jobs = match data.get("jobs") {
        Some(JsonValue::List(items)) => items,
        _ => {
            return Err(StillgateError::new(format!(
                "history export at {shown} carries no jobs list"
            )))
        }
    };
    parse_job_records(jobs)
}

/// Load combined execution history (`jobs`, `check_runs`, `statuses`) from a local JSON file.
pub fn load_history_full(path: &Path) -> Result<History, StillgateError> {
    let (text, shown) = read_utf8_input(path, "history export")?;
    parse_history_full_str(&text, &shown)
}

/// The job records of an execution history export, in file order.
pub fn load_history(path: &Path) -> Result<Vec<Record>, StillgateError> {
    let (text, shown) = read_utf8_input(path, "history export")?;
    parse_history_str(&text, &shown)
}

fn window_from_stamps(stamps: &[i128]) -> Option<JsonValue> {
    if stamps.is_empty() {
        return None;
    }
    let first = *stamps.iter().min().expect("stamps");
    let last = *stamps.iter().max().expect("stamps");
    Some(JsonValue::object(vec![
        ("first", JsonValue::text(date_text_of_instant(first))),
        ("last", JsonValue::text(date_text_of_instant(last))),
    ]))
}

/// The first and last dates touched by any job, check run, or commit status.
pub fn history_window_full(history: &History) -> Option<JsonValue> {
    let mut stamps: Vec<i128> = Vec::new();
    for record in &history.jobs {
        if let Some(stamp) = record.started_at {
            stamps.push(stamp);
        }
        if let Some(stamp) = record.completed_at {
            stamps.push(stamp);
        }
    }
    for cr in &history.check_runs {
        if let Some(stamp) = cr.started_at {
            stamps.push(stamp);
        }
        if let Some(stamp) = cr.completed_at {
            stamps.push(stamp);
        }
    }
    for st in &history.statuses {
        if let Some(stamp) = st.created_at {
            stamps.push(stamp);
        }
        if let Some(stamp) = st.updated_at {
            stamps.push(stamp);
        }
    }
    window_from_stamps(&stamps)
}

/// The first and last dates any record touches, as the window
/// object the report carries, or None when no record carries a
/// timestamp.
pub fn history_window(records: &[Record]) -> Option<JsonValue> {
    let mut stamps: Vec<i128> = Vec::new();
    for record in records {
        if let Some(stamp) = record.started_at {
            stamps.push(stamp);
        }
        if let Some(stamp) = record.completed_at {
            stamps.push(stamp);
        }
    }
    window_from_stamps(&stamps)
}

fn resolve_manifest_path(base_dir: &Path, raw: &str) -> PathBuf {
    let path = PathBuf::from(raw);
    if path.is_absolute() || base_dir.as_os_str().is_empty() {
        path
    } else {
        base_dir.join(path)
    }
}

/// Parse an offline multi-repo manifest JSON string, resolving relative paths
/// against `base_dir`.
pub fn parse_manifest_str(
    text: &str,
    base_dir: &Path,
    shown: &str,
) -> Result<Vec<ManifestEntry>, StillgateError> {
    let data = parse_json_str(text, "repos manifest", shown)?;
    let entries = match data.get("repos") {
        Some(JsonValue::List(items)) if !items.is_empty() => items,
        _ => {
            return Err(StillgateError::new(format!(
                "repos manifest at {shown} carries no repos list"
            )))
        }
    };
    let mut out = Vec::with_capacity(entries.len());
    for (position, entry) in entries.iter().enumerate() {
        if !entry.is_object() {
            return Err(StillgateError::new(format!(
                "repos manifest entry {position} is not a mapping"
            )));
        }
        let req_str = |key: &str| -> Result<String, StillgateError> {
            match entry.get(key) {
                Some(JsonValue::Text(text)) if !text.is_empty() => Ok(text.clone()),
                _ => Err(StillgateError::new(format!(
                    "repos manifest entry {position} carries a {key} that is not a non empty string"
                ))),
            }
        };
        let repo = req_str("repo")?;
        let protection = resolve_manifest_path(base_dir, &req_str("protection")?);
        let workflows = resolve_manifest_path(base_dir, &req_str("workflows")?);
        let history = resolve_manifest_path(base_dir, &req_str("history")?);
        let branch = match entry.get("branch") {
            None => PyText::from_plain("main"),
            Some(JsonValue::Text(text)) if !text.is_empty() => PyText::from_plain(text),
            Some(_) => {
                return Err(StillgateError::new(format!(
                "repos manifest entry {position} carries a branch that is not a non empty string"
            )))
            }
        };
        out.push(ManifestEntry {
            repo,
            branch,
            protection,
            workflows,
            history,
        });
    }
    Ok(out)
}

/// Load an offline multi-repo manifest JSON file for `--repos`.
pub fn load_manifest(path: &Path) -> Result<Vec<ManifestEntry>, StillgateError> {
    let (text, shown) = read_utf8_input(path, "repos manifest")?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new(""));
    parse_manifest_str(&text, base_dir, &shown)
}
