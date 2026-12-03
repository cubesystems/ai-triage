use std::env;
use std::fs;
use std::process::ExitCode;

use ai_triage::Result;
use ai_triage::api::Client;
use ai_triage::prompt::{DEFAULT_MODEL, MODEL_VARIABLE};
use ai_triage::tools::Project;
use ai_triage::triage::triage;
use ai_triage::verdict::Verdict;

const USAGE: &str = "Usage: ai-triage <scanner output>, run from the scanned project directory";
const END_TURN: &str = "end_turn";

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("ai-triage: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Succeeds only when Claude judges every failing finding unreachable in production.
fn run() -> Result<ExitCode> {
    let report_path = env::args().nth(1).ok_or(USAGE)?;
    let report = fs::read_to_string(report_path)?;
    let client = Client::from_env()?;
    let project = Project::new(&env::current_dir()?)?;
    let model = env::var(MODEL_VARIABLE).unwrap_or_else(|_| DEFAULT_MODEL.to_string());

    let outcome = triage(&client, &project, &model, &report)?;
    println!("{}", outcome.usage.summary(&model));
    if outcome.message["stop_reason"] != END_TURN {
        eprintln!(
            "Triage stopped without a verdict: {}",
            outcome.message["stop_reason"]
        );
        return Ok(ExitCode::FAILURE);
    }

    let verdict = Verdict::from_message(&outcome.message)?;
    for line in verdict.lines() {
        println!("{line}");
    }
    Ok(if verdict.exposed() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}
