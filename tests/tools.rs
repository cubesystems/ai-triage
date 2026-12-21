use std::fs;

use ai_triage::tools::{
    ADVISORY_DOMAINS, LIST_DIRECTORY, MAX_TOOL_OUTPUT, Project, READ_FILE, SEARCH, WEB_FETCH,
    definitions, limited,
};
use serde_json::json;
use tempfile::TempDir;

fn project() -> (TempDir, Project) {
    let root = TempDir::new().unwrap();
    fs::create_dir_all(root.path().join("src")).unwrap();
    fs::create_dir_all(root.path().join("node_modules/lodash")).unwrap();
    fs::write(
        root.path().join("src/app.js"),
        "import x from \"lodash\";\nconsole.log(x);\n",
    )
    .unwrap();
    fs::write(
        root.path().join("node_modules/lodash/index.js"),
        "import x from \"lodash\";\n",
    )
    .unwrap();
    let project = Project::new(root.path()).unwrap();
    (root, project)
}

#[test]
fn reads_a_file_inside_the_root() {
    let (_root, project) = project();
    let output = project
        .run(READ_FILE, &json!({ "path": "src/app.js" }))
        .unwrap();
    assert!(output.starts_with("import x"));
}

#[test]
fn refuses_paths_outside_the_root() {
    let (_root, project) = project();
    let error = project
        .run(READ_FILE, &json!({ "path": ".." }))
        .unwrap_err();
    assert!(error.to_string().contains("outside the project directory"));
}

#[test]
fn lists_directories_with_a_trailing_slash() {
    let (_root, project) = project();
    let output = project
        .run(LIST_DIRECTORY, &json!({ "path": "." }))
        .unwrap();
    assert_eq!(output, "node_modules/\nsrc/");
}

#[test]
fn search_reports_matches_and_skips_dependency_directories() {
    let (_root, project) = project();
    let output = project
        .run(
            SEARCH,
            &json!({ "pattern": "from \"lodash\"", "path": "." }),
        )
        .unwrap();
    assert_eq!(output, "src/app.js:1: import x from \"lodash\";");
}

#[test]
fn search_without_matches_says_so() {
    let (_root, project) = project();
    let output = project
        .run(SEARCH, &json!({ "pattern": "axios", "path": "src" }))
        .unwrap();
    assert_eq!(output, "No matches.");
}

#[test]
fn rejects_unknown_tools_and_missing_fields() {
    let (_root, project) = project();
    assert!(project.run("delete", &json!({ "path": "." })).is_err());
    assert!(project.run(SEARCH, &json!({ "path": "." })).is_err());
}

#[test]
fn limits_long_output_on_a_character_boundary() {
    let text = "ā".repeat(MAX_TOOL_OUTPUT);
    let output = limited(text);
    assert!(output.ends_with("[truncated]"));
    assert!(output.len() <= MAX_TOOL_OUTPUT + "\n[truncated]".len());
}

#[test]
fn web_fetch_is_limited_to_advisory_databases() {
    let tools = definitions();
    let web_fetch = tools
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == WEB_FETCH)
        .unwrap();

    assert_eq!(web_fetch["allowed_domains"], json!(ADVISORY_DOMAINS));
    assert!(web_fetch["max_uses"].is_u64());
}
