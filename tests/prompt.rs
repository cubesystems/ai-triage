use std::fs;

use ai_triage::prompt::{INSTRUCTIONS_FILE, SYSTEM, instructions, system};
use tempfile::TempDir;

#[test]
fn reads_the_project_instructions_file_when_it_has_text() {
    let root = TempDir::new().unwrap();
    assert_eq!(instructions(None, root.path()).unwrap(), None);

    fs::write(root.path().join(INSTRUCTIONS_FILE), " \n").unwrap();
    assert_eq!(instructions(None, root.path()).unwrap(), None);

    fs::write(root.path().join(INSTRUCTIONS_FILE), "Only the API ships.").unwrap();

    assert_eq!(
        instructions(None, root.path()).unwrap().as_deref(),
        Some("Only the API ships.")
    );
}

#[test]
fn fails_when_the_project_instructions_file_cannot_be_read() {
    let root = TempDir::new().unwrap();
    fs::create_dir(root.path().join(INSTRUCTIONS_FILE)).unwrap();

    assert!(instructions(None, root.path()).is_err());
}

#[test]
fn a_given_file_overrides_the_project_instructions_file() {
    let root = TempDir::new().unwrap();
    fs::write(root.path().join(INSTRUCTIONS_FILE), "Project notes.").unwrap();
    let given = root.path().join("ci-notes.md");
    fs::write(&given, "CI notes.").unwrap();

    assert_eq!(
        instructions(Some(&given), root.path()).unwrap().as_deref(),
        Some("CI notes.")
    );
    assert!(instructions(Some(&root.path().join("missing.md")), root.path()).is_err());
}

#[test]
fn appends_the_notes_to_the_system_prompt() {
    assert_eq!(system(None), SYSTEM);

    let prompt = system(Some("Only the API ships."));

    assert!(prompt.starts_with(SYSTEM));
    assert!(prompt.contains("<project-notes>\nOnly the API ships.\n</project-notes>"));
}
