use std::fs;

use ai_triage::tools::Project;
use ai_triage::triage::tool_results;
use serde_json::json;
use tempfile::TempDir;

#[test]
fn answers_every_tool_call_and_marks_failures() {
    let root = TempDir::new().unwrap();
    fs::write(root.path().join("Dockerfile"), "FROM nginx\n").unwrap();
    let project = Project::new(root.path()).unwrap();
    let message = json!({
        "content": [
            { "type": "text", "text": "Checking." },
            { "type": "tool_use", "id": "a", "name": "read_file", "input": { "path": "Dockerfile" } },
            { "type": "tool_use", "id": "b", "name": "read_file", "input": { "path": "missing" } },
        ],
    });

    let results = tool_results(&project, &message);

    assert_eq!(results.len(), 2);
    assert_eq!(results[0]["tool_use_id"], "a");
    assert_eq!(results[0]["content"], "FROM nginx\n");
    assert_eq!(results[0]["is_error"], false);
    assert_eq!(results[1]["tool_use_id"], "b");
    assert_eq!(results[1]["is_error"], true);
}
