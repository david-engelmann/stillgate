use stillgate::jsonvalue::{parse_json, JsonValue};
use stillgate::pytext::PyText;
use stillgate::{
    build_report_full, history_window_full, parse_history_full_str, parse_protection_checks_str,
    parse_workflows_mem, render_json, render_markdown,
};
use wasm_bindgen::prelude::*;

fn json_str(text: &str) -> String {
    render_json(&JsonValue::text(text)).trim_end().to_string()
}

fn error_response(message: &str) -> String {
    format!(
        "{{\n  \"ok\": false,\n  \"error\": {}\n}}",
        json_str(message)
    )
}

fn eval_inner(request_json: &str) -> Result<String, String> {
    let req = parse_json(request_json)
        .map_err(|_| "invalid playground request JSON".to_string())?;
    if !req.is_object() {
        return Err("playground request must be a JSON object".to_string());
    }
    let branch_str = match req.get("branch") {
        Some(JsonValue::Text(s)) if !s.is_empty() => s.as_str(),
        _ => "main",
    };
    let protection_text = req
        .get("protection")
        .and_then(|v| v.as_text())
        .ok_or_else(|| "protection field is required".to_string())?;
    let history_text = req
        .get("history")
        .and_then(|v| v.as_text())
        .ok_or_else(|| "history field is required".to_string())?;
    let workflows_obj = req
        .get("workflows")
        .and_then(|v| v.as_object())
        .ok_or_else(|| "workflows mapping is required".to_string())?;

    let mut workflow_files: Vec<(String, String)> = Vec::with_capacity(workflows_obj.len());
    for (name, val) in workflows_obj {
        let body = val
            .as_text()
            .ok_or_else(|| format!("workflow entry {name} must be YAML text"))?;
        workflow_files.push((name.clone(), body.to_string()));
    }

    let checks = parse_protection_checks_str(protection_text, "protection.json")
        .map_err(|err| format!("stillgate: {}", err.message))?;
    let workflows =
        parse_workflows_mem(&workflow_files).map_err(|err| format!("stillgate: {}", err.message))?;
    let history = parse_history_full_str(history_text, "history.json")
        .map_err(|err| format!("stillgate: {}", err.message))?;
    let window = history_window_full(&history);
    let branch = PyText::from_plain(branch_str);
    let report = build_report_full(&checks, &workflows, &history, &branch, window)
        .map_err(|err| format!("stillgate: {}", err.message))?;

    let paper = match report.get("summary").and_then(|s| s.get("paper")) {
        Some(JsonValue::Int(count)) => *count,
        _ => 0,
    };
    let check_exit_code = if paper > 0 { 1 } else { 0 };
    let json_rendered = render_json(&report);
    let md_bytes = render_markdown(&report);
    let md_rendered = String::from_utf8_lossy(&md_bytes).into_owned();

    Ok(format!(
        "{{\n  \"ok\": true,\n  \"version\": {},\n  \"check_exit_code\": {check_exit_code},\n  \"report\": {},\n  \"json_report\": {},\n  \"markdown_report\": {}\n}}",
        json_str(env!("CARGO_PKG_VERSION")),
        json_rendered.trim_end(),
        json_str(&json_rendered),
        json_str(&md_rendered),
    ))
}

/// Evaluate branch protection, `.github/workflows` YAML files, and CI run
/// history inside WASM/browser memory with zero network calls.
#[wasm_bindgen]
pub fn evaluate_playground(request_json: &str) -> String {
    match eval_inner(request_json) {
        Ok(ok_json) => ok_json,
        Err(err) => error_response(&err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_classic_four_verdict_preset() {
        let req = r#"{
          "branch": "main",
          "protection": "{\"required_status_checks\":{\"checks\":[{\"app_id\":15368,\"context\":\"ci / build\"},{\"app_id\":15368,\"context\":\"ci / lint\"},{\"app_id\":15368,\"context\":\"ci / package\"},{\"app_id\":15368,\"context\":\"tests / test\"}]}}",
          "workflows": {
            "ci.yml": "name: ci\non:\n  pull_request:\n    branches: [main]\njobs:\n  build:\n    runs-on: ubuntu-latest\n  lint:\n    if: github.event_name == 'pull_request'\n    runs-on: ubuntu-latest\n  bundle:\n    runs-on: ubuntu-latest\n",
            "tests.yml": "name: tests\non:\n  pull_request:\n    branches: [main]\n    paths: [\"src/**\"]\njobs:\n  test:\n    runs-on: ubuntu-latest\n"
          },
          "history": "{\"jobs\":[{\"name\":\"package\",\"workflow_name\":\"ci\",\"status\":\"completed\",\"conclusion\":\"success\",\"started_at\":\"2026-09-20T09:00:00Z\",\"completed_at\":\"2026-09-20T09:05:00Z\"},{\"name\":\"build\",\"workflow_name\":\"ci\",\"status\":\"completed\",\"conclusion\":\"success\",\"started_at\":\"2026-10-15T09:00:00Z\",\"completed_at\":\"2026-10-15T09:04:00Z\"},{\"name\":\"lint\",\"workflow_name\":\"ci\",\"status\":\"completed\",\"conclusion\":\"skipped\",\"started_at\":\"2026-10-15T09:00:10Z\",\"completed_at\":\"2026-10-15T09:00:11Z\"}]}"
        }"#;
        let resp = evaluate_playground(req);
        let parsed = parse_json(&resp).expect("valid JSON");
        assert_eq!(parsed.get("ok"), Some(&JsonValue::Bool(true)));
        assert_eq!(parsed.get("check_exit_code"), Some(&JsonValue::Int(1)));
        let md = parsed.get("markdown_report").unwrap().as_text().unwrap();
        assert!(md.contains("| ci / build | ci / build | alive | 2026-10-15 |"));
        assert!(md.contains("| ci / lint | ci / lint | skipped only (job carries an if condition) | never |"));
        assert!(md.contains("| ci / package | none | no producer | 2026-09-20 |"));
        assert!(md.contains("| tests / test | tests / test | never ran (path filtered trigger) | never |"));
    }

    #[test]
    fn evaluates_app_pinned_required_check() {
        let req = r#"{
          "branch": "main",
          "protection": "[{\"type\":\"required_status_checks\",\"parameters\":{\"required_status_checks\":[{\"context\":\"knowledge-review\",\"integration_id\":4201}]}}]",
          "workflows": {
            "ci.yml": "name: ci\non: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n"
          },
          "history": "{\"check_runs\":[{\"name\":\"knowledge-review\",\"status\":\"completed\",\"conclusion\":\"success\",\"started_at\":\"2026-12-08T10:00:00Z\",\"completed_at\":\"2026-12-08T10:01:00Z\",\"app\":{\"id\":4201,\"slug\":\"knowledge-reviewer\"}}]}"
        }"#;
        let resp = evaluate_playground(req);
        let parsed = parse_json(&resp).expect("valid JSON");
        assert_eq!(parsed.get("ok"), Some(&JsonValue::Bool(true)));
        assert_eq!(parsed.get("check_exit_code"), Some(&JsonValue::Int(0)));
        let md = parsed.get("markdown_report").unwrap().as_text().unwrap();
        assert!(md.contains("| knowledge-review | app (integration_id 4201) | alive"));
    }

    #[test]
    fn refuses_duplicate_json_key_cleanly() {
        let req = r#"{
          "branch": "main",
          "protection": "{\"required_status_checks\":{\"checks\":[{\"context\":\"fake\",\"context\":\"real\"}]}}",
          "workflows": {"ci.yml": "name: ci\non: push\njobs:\n  real:\n    runs-on: ubuntu-latest\n"},
          "history": "{\"jobs\":[]}"
        }"#;
        let resp = evaluate_playground(req);
        let parsed = parse_json(&resp).expect("valid JSON");
        assert_eq!(parsed.get("ok"), Some(&JsonValue::Bool(false)));
        let err = parsed.get("error").unwrap().as_text().unwrap();
        assert!(err.contains("carries the key context more than once"));
    }
}
