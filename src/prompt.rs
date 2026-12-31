use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use regex::Regex;
use serde_json::{Value, json};

use crate::Result;

pub const DEFAULT_MODEL: &str = "claude-haiku-5-5";
pub const MODEL_VARIABLE: &str = "AI_TRIAGE_MODEL";
pub const MAX_TOKENS: u32 = 16_000;
/// USD per million tokens for DEFAULT_MODEL, prompts up to 100K tokens.
pub const INPUT_PRICE: f64 = 0.1;
pub const OUTPUT_PRICE: f64 = 0.5;
/// Project notes read from the scanned directory when no other file is given.
pub const INSTRUCTIONS_FILE: &str = ".ai-triage.md";
/// CVE and GitHub advisory IDs, which OSV serves records for.
const ADVISORY_ID: &str = r"\b(CVE-\d{4}-\d{4,}|GHSA(?:-[0-9a-z]{4}){3})\b";
const OSV_RECORD: &str = "https://api.osv.dev/v1/vulns/";

pub const SYSTEM: &str = "You triage a failed dependency or image vulnerability scan of the project in the current directory.
The scanner output lists what it found. Only the findings the scanner reports as failing count; allowlisted or ignored ones are already accepted, ignore them.
For each failing advisory, decide whether an attacker can reach its vulnerable code in production for this app.
Judge reachability before reading any advisory:
1. Find what was scanned. When the scanner output names the image's Dockerfile or build stage, judge that image only; the project can build several.
2. Find what runs in production: the image's entrypoint or command, or its base image's when it sets none, the configuration it reads, and the commands and probes in the deployment manifests.
3. Check whether any of it runs, loads or links the vulnerable package, directly or through another package.
If the project files show that none of it does, the advisory is not exposed: being installed in the image does not matter, and neither does a missing or unreadable advisory. Do not look the advisory up; name what runs in production in the reason.
If some of it does, or the files leave it unclear, learn what the advisory affects before judging it: the vulnerable function, component or command, and the conditions an attack needs. Never judge from its title alone.
Read that from the scanner's machine-readable report in the project directory when there is one (such as grype-report.json); search it for the advisory ID, as it can be too large to read whole.
Otherwise fetch the advisory record with web_fetch from the advisory URLs after the scanner output or in it. If no advisory text can be found, say so in the reason.
Use the tools to read the project: what ships and runs (Dockerfile, build config, manifests) and whether shipped code uses the vulnerable package or function. Comments in the scanner config record earlier decisions.
Follow the vulnerable package from where it is configured to where shipped code uses it before deciding.
Code that runs only during install, build, tests or local development and never ships is not exposed.
Findings without a known vulnerability (yanked, unmaintained or deprecated packages, informational warnings) are not exposed.
If the evidence does not rule exposure out, mark the advisory exposed.
Give each reason in one or two sentences naming the dependency path and why it does or does not ship.
List every other cause the scanner reports for failing that is not an advisory (a pending reboot, an unreachable host, a policy or configuration error) under failures.
Such a failure is exposed when it leaves production running code with a known vulnerability or keeps the scan from checking everything; otherwise it is not exposed.
Give each failure reason in one or two sentences naming what is affected and why it does or does not matter in production.";

/// The given file, else the project's instructions file when it exists.
pub fn instructions(file: Option<&Path>, project_dir: &Path) -> Result<Option<String>> {
    if let Some(file) = file {
        return Ok(Some(fs::read_to_string(file)?));
    }
    match fs::read_to_string(project_dir.join(INSTRUCTIONS_FILE)) {
        Ok(notes) if notes.trim().is_empty() => Ok(None),
        Ok(notes) => Ok(Some(notes)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub fn system(instructions: Option<&str>) -> String {
    match instructions {
        Some(notes) => format!(
            "{SYSTEM}\nThe project's maintainers wrote these notes on how it is built and run; check them against the files:\n<project-notes>\n{notes}\n</project-notes>"
        ),
        None => SYSTEM.to_string(),
    }
}

/// OSV record URLs for the advisory IDs in the report, first appearance first.
pub fn advisory_urls(report: &str) -> Vec<String> {
    let expression = Regex::new(ADVISORY_ID).expect("valid advisory ID pattern");
    let mut urls: Vec<String> = Vec::new();
    for found in expression.find_iter(report) {
        let url = format!("{OSV_RECORD}{}", found.as_str());
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    urls
}

/// The advisory URLs go in the user message: web_fetch opens only URLs the conversation holds.
pub fn first_message(report: &str) -> Value {
    let mut content = format!("<scanner-output>\n{report}\n</scanner-output>");
    let urls = advisory_urls(report);
    if !urls.is_empty() {
        content.push_str("\nAdvisory records:\n");
        content.push_str(&urls.join("\n"));
    }
    json!({ "role": "user", "content": content })
}

pub fn verdict_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "findings": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "advisory": { "type": "string" },
                        "package": { "type": "string" },
                        "exposed": { "type": "boolean" },
                        "reason": { "type": "string" },
                    },
                    "required": ["advisory", "package", "exposed", "reason"],
                    "additionalProperties": false,
                },
            },
            "failures": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "failure": { "type": "string" },
                        "exposed": { "type": "boolean" },
                        "reason": { "type": "string" },
                    },
                    "required": ["failure", "exposed", "reason"],
                    "additionalProperties": false,
                },
            },
        },
        "required": ["findings", "failures"],
        "additionalProperties": false,
    })
}
