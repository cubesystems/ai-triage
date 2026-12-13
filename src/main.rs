use std::env;
use std::fs;
use std::process::ExitCode;

use ai_triage::Result;
use ai_triage::api::Client;
use ai_triage::args::Args;
use ai_triage::prompt::{DEFAULT_MODEL, MODEL_VARIABLE, instructions, system};
use ai_triage::tools::Project;
use ai_triage::triage::triage;
use ai_triage::verdict::Verdict;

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
    let args = Args::parse(env::args().skip(1))?;
    let report = fs::read_to_string(&args.report)?;
    let client = Client::from_env()?;
    let project_dir = env::current_dir()?;
    let project = Project::new(&project_dir)?;
    let model = env::var(MODEL_VARIABLE).unwrap_or_else(|_| DEFAULT_MODEL.to_string());
    let notes = instructions(args.instructions.as_deref(), &project_dir)?;

    let outcome = triage(
        &client,
        &project,
        &model,
        &system(notes.as_deref()),
        &report,
    )?;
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
