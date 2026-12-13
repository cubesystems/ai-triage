use std::path::Path;

use ai_triage::args::Args;

fn parse(args: &[&str]) -> ai_triage::Result<Args> {
    Args::parse(args.iter().map(|arg| arg.to_string()))
}

#[test]
fn reads_the_report_alone() {
    let args = parse(&["audit.txt"]).unwrap();

    assert_eq!(args.report, Path::new("audit.txt"));
    assert!(args.instructions.is_none());
}

#[test]
fn reads_instructions_before_or_after_the_report() {
    for args in [
        parse(&["--instructions", "notes.md", "audit.txt"]).unwrap(),
        parse(&["audit.txt", "--instructions", "notes.md"]).unwrap(),
    ] {
        assert_eq!(args.report, Path::new("audit.txt"));
        assert_eq!(args.instructions.as_deref(), Some(Path::new("notes.md")));
    }
}

#[test]
fn rejects_a_missing_report_a_second_report_or_a_flag_without_a_file() {
    assert!(parse(&[]).is_err());
    assert!(parse(&["a.txt", "b.txt"]).is_err());
    assert!(parse(&["audit.txt", "--instructions"]).is_err());
}
