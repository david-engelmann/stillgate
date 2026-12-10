//! The stillgate command, the binary door of the crate.
//!
//! Argument words arrive as operating system words and never pass
//! through a lossy text conversion, so paths are carried as paths
//! and the branch word is carried in points. A refusal from the
//! library goes to standard error with the stillgate prefix at exit
//! two, an argument refusal prints the usage text alone to standard
//! error at exit two, and success prints the report to standard
//! output at exit zero (or exit one under --check when at least one
//! required check stands on paper).

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use stillgate::ingest::{
    history_window_full, load_history_full, load_manifest, load_protection_checks, load_workflows,
};
use stillgate::jsonvalue::JsonValue;
use stillgate::pytext::PyText;
use stillgate::report::{
    build_batch_report, build_report_full, render_batch_markdown, render_json, render_markdown,
    RepoAudit,
};

const USAGE: &str = "usage: stillgate [-h] [-V] [--protection PROTECTION --workflows WORKFLOWS\n                 --history HISTORY] [--repos REPOS] [--branch BRANCH]\n                 [--json] [--markdown] [--check] [--completions SHELL]";

const HELP_TAIL: &str = "\n\nReconcile required status checks against the jobs CI actually executes and the\nhistory it left behind.\n\noptions:\n  -h, --help            show this help message and exit\n  -V, --version         show program's version number and exit\n  --protection PROTECTION\n                        branch protection or ruleset export, JSON\n  --workflows WORKFLOWS\n                        folder of workflow definitions\n  --history HISTORY     execution history export, JSON\n  --repos REPOS         offline multi-repo manifest, JSON\n  --branch BRANCH       branch the protection export covers\n  --json                print the JSON rendering (default)\n  --markdown            print the markdown rendering instead of the JSON\n                        rendering\n  --check               exit 1 when the report names at least one paper check\n  --completions SHELL   print shell completion script for bash, zsh, fish, or\n                        powershell and exit\n";

const WRITE_REFUSAL: &str = "stillgate: the report cannot be written";

#[derive(Clone, Copy, PartialEq, Eq)]
enum LongOption {
    Help,
    Version,
    Protection,
    Workflows,
    History,
    Repos,
    Branch,
    Json,
    Markdown,
    Check,
    Completions,
}

const LONG_OPTIONS: [(&[u8], LongOption); 11] = [
    (b"help", LongOption::Help),
    (b"version", LongOption::Version),
    (b"protection", LongOption::Protection),
    (b"workflows", LongOption::Workflows),
    (b"history", LongOption::History),
    (b"repos", LongOption::Repos),
    (b"branch", LongOption::Branch),
    (b"json", LongOption::Json),
    (b"markdown", LongOption::Markdown),
    (b"check", LongOption::Check),
    (b"completions", LongOption::Completions),
];

enum Outcome {
    Help,
    Version,
    Completions(&'static str),
    UsageRefusal,
    Run {
        protection: PathBuf,
        workflows: PathBuf,
        history: PathBuf,
        branch: PyText,
        markdown: bool,
        check: bool,
    },
    Batch {
        repos: PathBuf,
        markdown: bool,
        check: bool,
    },
}

fn resolve_long(name: &[u8]) -> Result<Option<LongOption>, ()> {
    for (full, option) in LONG_OPTIONS {
        if full == name {
            return Ok(Some(option));
        }
    }
    let mut candidates = LONG_OPTIONS
        .iter()
        .filter(|(full, _)| full.starts_with(name))
        .map(|(_, option)| *option);
    match (candidates.next(), candidates.next()) {
        (None, _) => Ok(None),
        (Some(option), None) => Ok(Some(option)),
        (Some(_), Some(_)) => Err(()),
    }
}

fn is_negative_number(bytes: &[u8]) -> bool {
    if bytes.first() != Some(&b'-') {
        return false;
    }
    let rest = &bytes[1..];
    let digits = |run: &[u8]| !run.is_empty() && run.iter().all(|byte| byte.is_ascii_digit());
    if let Some(after_dot) = rest.strip_prefix(b".") {
        return digits(after_dot);
    }
    let whole: usize = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
    if whole == 0 {
        return false;
    }
    if whole == rest.len() {
        return true;
    }
    if rest[whole] == b'.' {
        return digits(&rest[whole + 1..]);
    }
    false
}

fn is_value_like(bytes: &[u8]) -> bool {
    match bytes.first() {
        None => true,
        Some(b'-') => bytes.len() == 1 || is_negative_number(bytes),
        Some(_) => true,
    }
}

#[cfg(unix)]
fn word_bytes(word: &OsString) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    word.as_os_str().as_bytes().to_vec()
}

#[cfg(not(unix))]
fn word_bytes(word: &OsString) -> Vec<u8> {
    word.to_string_lossy().into_owned().into_bytes()
}

#[cfg(unix)]
fn path_from_bytes(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    PathBuf::from(OsString::from_vec(bytes.to_vec()))
}

#[cfg(not(unix))]
fn path_from_bytes(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}

fn parse(words: Vec<OsString>) -> Outcome {
    let bytes: Vec<Vec<u8>> = words.iter().map(word_bytes).collect();
    let mut protection: Option<PathBuf> = None;
    let mut workflows: Option<PathBuf> = None;
    let mut history: Option<PathBuf> = None;
    let mut repos: Option<PathBuf> = None;
    let mut branch: Option<PyText> = None;
    let mut json = false;
    let mut markdown = false;
    let mut check = false;
    let mut completions: Option<&'static str> = None;
    let mut extras = false;
    let mut after_separator = false;
    let mut index = 0;
    while index < words.len() {
        let word = &bytes[index];
        if after_separator {
            extras = true;
            index += 1;
            continue;
        }
        if word == b"--" {
            after_separator = true;
            extras = true;
            index += 1;
            continue;
        }
        if word.len() > 2 && word.starts_with(b"--") {
            let body = &word[2..];
            let (name, explicit) = match body.iter().position(|byte| *byte == b'=') {
                Some(position) => (&body[..position], Some(&body[position + 1..])),
                None => (body, None),
            };
            let option = match resolve_long(name) {
                Ok(Some(option)) => option,
                Ok(None) => {
                    extras = true;
                    index += 1;
                    continue;
                }
                Err(()) => return Outcome::UsageRefusal,
            };
            match option {
                LongOption::Help => {
                    if explicit.is_some() {
                        return Outcome::UsageRefusal;
                    }
                    return Outcome::Help;
                }
                LongOption::Version => {
                    if explicit.is_some() {
                        return Outcome::UsageRefusal;
                    }
                    return Outcome::Version;
                }
                LongOption::Json => {
                    if explicit.is_some() {
                        return Outcome::UsageRefusal;
                    }
                    json = true;
                    index += 1;
                }
                LongOption::Markdown => {
                    if explicit.is_some() {
                        return Outcome::UsageRefusal;
                    }
                    markdown = true;
                    index += 1;
                }
                LongOption::Check => {
                    if explicit.is_some() {
                        return Outcome::UsageRefusal;
                    }
                    check = true;
                    index += 1;
                }
                LongOption::Completions => {
                    let (value_bytes, step) = match explicit {
                        Some(value) => (value.to_vec(), 1),
                        None => match bytes.get(index + 1) {
                            Some(next) if is_value_like(next) => (next.clone(), 2),
                            _ => return Outcome::UsageRefusal,
                        },
                    };
                    let shell = match value_bytes.as_slice() {
                        b"bash" => "bash",
                        b"zsh" => "zsh",
                        b"fish" => "fish",
                        b"powershell" => "powershell",
                        _ => return Outcome::UsageRefusal,
                    };
                    completions = Some(shell);
                    index += step;
                }
                LongOption::Protection
                | LongOption::Workflows
                | LongOption::History
                | LongOption::Repos
                | LongOption::Branch => {
                    let (value_word, value_bytes, step) = match explicit {
                        Some(value) => (None, value.to_vec(), 1),
                        None => match bytes.get(index + 1) {
                            Some(next) if is_value_like(next) => {
                                (Some(&words[index + 1]), next.clone(), 2)
                            }
                            _ => return Outcome::UsageRefusal,
                        },
                    };
                    if option == LongOption::Branch {
                        branch = Some(PyText::from_bytes(&value_bytes));
                    } else {
                        let path = match value_word {
                            Some(word) => PathBuf::from(word.clone()),
                            None => path_from_bytes(&value_bytes),
                        };
                        match option {
                            LongOption::Protection => protection = Some(path),
                            LongOption::Workflows => workflows = Some(path),
                            LongOption::Repos => repos = Some(path),
                            _ => history = Some(path),
                        }
                    }
                    index += step;
                }
            }
            continue;
        }
        if word.len() > 1 && word[0] == b'-' && !is_negative_number(word) {
            if word[1] == b'h' {
                if word.len() > 2 && word[2] == b'=' {
                    return Outcome::UsageRefusal;
                }
                return Outcome::Help;
            }
            if word[1] == b'V' {
                if word.len() > 2 {
                    return Outcome::UsageRefusal;
                }
                return Outcome::Version;
            }
            extras = true;
            index += 1;
            continue;
        }
        extras = true;
        index += 1;
    }
    if extras || (json && markdown) {
        return Outcome::UsageRefusal;
    }
    if let Some(shell) = completions {
        if protection.is_some()
            || workflows.is_some()
            || history.is_some()
            || repos.is_some()
            || branch.is_some()
            || json
            || markdown
            || check
        {
            return Outcome::UsageRefusal;
        }
        return Outcome::Completions(shell);
    }
    if let Some(repos_path) = repos {
        if protection.is_some() || workflows.is_some() || history.is_some() || branch.is_some() {
            return Outcome::UsageRefusal;
        }
        return Outcome::Batch {
            repos: repos_path,
            markdown,
            check,
        };
    }
    match (protection, workflows, history) {
        (Some(protection), Some(workflows), Some(history)) => Outcome::Run {
            protection,
            workflows,
            history,
            branch: branch.unwrap_or_else(|| PyText::from_plain("main")),
            markdown,
            check,
        },
        _ => Outcome::UsageRefusal,
    }
}

fn paper_count(report: &JsonValue) -> i64 {
    match report.get("summary").and_then(|s| s.get("paper")) {
        Some(JsonValue::Int(count)) => *count,
        _ => 0,
    }
}

fn run(
    protection: &Path,
    workflows: &Path,
    history: &Path,
    branch: &PyText,
    markdown: bool,
) -> Result<(Vec<u8>, i64), String> {
    let checks = load_protection_checks(protection).map_err(|error| error.message)?;
    let workflow_list = load_workflows(workflows).map_err(|error| error.message)?;
    let full_history = load_history_full(history).map_err(|error| error.message)?;
    let window = history_window_full(&full_history);
    let report = build_report_full(&checks, &workflow_list, &full_history, branch, window)
        .map_err(|error| error.message)?;
    let paper = paper_count(&report);
    let rendered = if markdown {
        render_markdown(&report)
    } else {
        render_json(&report).into_bytes()
    };
    Ok((rendered, paper))
}

fn run_batch(repos_path: &Path, markdown: bool) -> Result<(Vec<u8>, i64), String> {
    let entries = load_manifest(repos_path).map_err(|error| error.message)?;
    let mut audits = Vec::with_capacity(entries.len());
    for entry in entries {
        let checks = load_protection_checks(&entry.protection).map_err(|error| error.message)?;
        let workflow_list = load_workflows(&entry.workflows).map_err(|error| error.message)?;
        let full_history = load_history_full(&entry.history).map_err(|error| error.message)?;
        let window = history_window_full(&full_history);
        let report = build_report_full(
            &checks,
            &workflow_list,
            &full_history,
            &entry.branch,
            window,
        )
        .map_err(|error| error.message)?;
        audits.push(RepoAudit {
            repo: entry.repo,
            report,
        });
    }
    let batch = build_batch_report(&audits);
    let paper = paper_count(&batch);
    let rendered = if markdown {
        render_batch_markdown(&batch)
    } else {
        render_json(&batch).into_bytes()
    };
    Ok((rendered, paper))
}

fn write_stdout(bytes: &[u8]) -> bool {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(bytes).is_ok() && lock.flush().is_ok()
}

fn write_stderr(bytes: &[u8]) {
    let stderr = std::io::stderr();
    let mut lock = stderr.lock();
    let _ = lock.write_all(bytes);
    let _ = lock.flush();
}

fn main() -> ExitCode {
    let words: Vec<OsString> = std::env::args_os().skip(1).collect();
    match parse(words) {
        Outcome::Help => {
            let mut help = String::from(USAGE);
            help.push_str(HELP_TAIL);
            if write_stdout(help.as_bytes()) {
                ExitCode::from(0)
            } else {
                write_stderr(format!("{WRITE_REFUSAL}\n").as_bytes());
                ExitCode::from(2)
            }
        }
        Outcome::Version => {
            let line = format!("stillgate {}\n", env!("CARGO_PKG_VERSION"));
            if write_stdout(line.as_bytes()) {
                ExitCode::from(0)
            } else {
                write_stderr(format!("{WRITE_REFUSAL}\n").as_bytes());
                ExitCode::from(2)
            }
        }
        Outcome::Completions(shell) => {
            let script = stillgate::completions::script(shell).expect("known shell");
            if write_stdout(script.as_bytes()) {
                ExitCode::from(0)
            } else {
                write_stderr(format!("{WRITE_REFUSAL}\n").as_bytes());
                ExitCode::from(2)
            }
        }
        Outcome::UsageRefusal => {
            write_stderr(format!("{USAGE}\n").as_bytes());
            ExitCode::from(2)
        }
        Outcome::Run {
            protection,
            workflows,
            history,
            branch,
            markdown,
            check,
        } => emit_outcome(
            run(&protection, &workflows, &history, &branch, markdown),
            check,
        ),
        Outcome::Batch {
            repos,
            markdown,
            check,
        } => emit_outcome(run_batch(&repos, markdown), check),
    }
}

fn emit_outcome(result: Result<(Vec<u8>, i64), String>, check: bool) -> ExitCode {
    match result {
        Ok((rendered, paper)) => {
            if !write_stdout(&rendered) {
                write_stderr(format!("{WRITE_REFUSAL}\n").as_bytes());
                ExitCode::from(2)
            } else if check && paper > 0 {
                ExitCode::from(1)
            } else {
                ExitCode::from(0)
            }
        }
        Err(message) => {
            write_stderr(format!("stillgate: {message}\n").as_bytes());
            ExitCode::from(2)
        }
    }
}
