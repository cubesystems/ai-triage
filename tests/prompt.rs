use std::fs;

use ai_triage::prompt::{
    INSTRUCTIONS_FILE, SYSTEM, advisory_urls, first_message, instructions, system,
};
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

#[test]
fn lists_an_osv_record_for_each_advisory_id_once() {
    let report = "busybox CVE-2026-38754 High\nssl_client CVE-2026-38754 High\n\
        | URL | https://github.com/guzzle/guzzle/security/advisories/GHSA-jxpx-53gf-mvvw |\n\
        | Advisory ID | PKSA-m2sm-vwsc-j9wy |";

    assert_eq!(
        advisory_urls(report),
        vec![
            "https://api.osv.dev/v1/vulns/CVE-2026-38754",
            "https://api.osv.dev/v1/vulns/GHSA-jxpx-53gf-mvvw",
        ]
    );
}

#[test]
fn puts_the_advisory_urls_after_the_scanner_output() {
    let message = first_message("lodash GHSA-p6mc-m468-83gw");

    assert_eq!(message["role"], "user");
    assert_eq!(
        message["content"],
        "<scanner-output>\nlodash GHSA-p6mc-m468-83gw\n</scanner-output>\n\
         Advisory records:\nhttps://api.osv.dev/v1/vulns/GHSA-p6mc-m468-83gw"
    );
    assert_eq!(
        first_message("pending reboot")["content"],
        "<scanner-output>\npending reboot\n</scanner-output>"
    );
}
