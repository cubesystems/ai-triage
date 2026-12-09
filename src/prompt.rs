use serde_json::{Value, json};

pub const DEFAULT_MODEL: &str = "claude-haiku-5-5";
pub const MODEL_VARIABLE: &str = "AI_TRIAGE_MODEL";
pub const MAX_TOKENS: u32 = 16_000;
/// USD per million tokens for DEFAULT_MODEL, prompts up to 100K tokens.
pub const INPUT_PRICE: f64 = 0.1;
pub const OUTPUT_PRICE: f64 = 0.5;

pub const SYSTEM: &str = "You triage a failed dependency or image vulnerability scan of the project in the current directory.
The scanner output lists what it found. Only the findings the scanner reports as failing count; allowlisted or ignored ones are already accepted, ignore them.
For each failing advisory, decide whether an attacker can reach its vulnerable code in production for this app.
Use the tools to read the project: what ships (Dockerfile, build config, manifests) and whether shipped code uses the vulnerable package or function. Comments in the scanner config record earlier decisions.
Code that runs only during install, build, tests or local development and never ships is not exposed.
Findings without a known vulnerability (yanked, unmaintained or deprecated packages, informational warnings) are not exposed.
If the evidence does not rule exposure out, mark the advisory exposed.
Give each reason in one or two sentences naming the dependency path and why it does or does not ship.
List every other cause the scanner reports for failing that is not an advisory (a pending reboot, an unreachable host, a policy or configuration error) under failures.
Such a failure is exposed when it leaves production running code with a known vulnerability or keeps the scan from checking everything; otherwise it is not exposed.
Give each failure reason in one or two sentences naming what is affected and why it does or does not matter in production.";

pub fn first_message(report: &str) -> Value {
    json!({
        "role": "user",
        "content": format!("<scanner-output>\n{report}\n</scanner-output>"),
    })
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
