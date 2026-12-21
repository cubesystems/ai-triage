use serde_json::{Value, json};

use crate::Result;
use crate::api::Client;
use crate::prompt::{MAX_TOKENS, first_message, verdict_schema};
use crate::tools::{Project, definitions};
use crate::verdict::Usage;

pub const MAX_ITERATIONS: usize = 30;
const TOOL_USE: &str = "tool_use";
/// The API stopped its own web_fetch loop; sending the answer back resumes it.
const PAUSE_TURN: &str = "pause_turn";

pub struct Outcome {
    /// The last response; its stop reason is `tool_use` when the round limit ran out.
    pub message: Value,
    pub usage: Usage,
}

/// Lets Claude read the project through the tools until it answers without a tool call.
pub fn triage(
    client: &Client,
    project: &Project,
    model: &str,
    system: &str,
    report: &str,
) -> Result<Outcome> {
    let tools = definitions();
    let output_config = json!({ "format": { "type": "json_schema", "schema": verdict_schema() } });
    let mut messages = vec![first_message(report)];
    let mut usage = Usage::default();
    let mut message = Value::Null;
    // web_fetch filters pages in a code container, which a resumed turn must reuse.
    let mut container = Value::Null;
    for _ in 0..MAX_ITERATIONS {
        let mut body = json!({
            "model": model,
            "max_tokens": MAX_TOKENS,
            "system": system,
            "tools": tools,
            "output_config": output_config,
            "messages": messages,
        });
        if !container.is_null() {
            body["container"] = container.clone();
        }
        message = client.create_message(&body)?;
        usage.add(&message);
        if message["container"]["id"].is_string() {
            container = message["container"]["id"].clone();
        }
        let stop_reason = &message["stop_reason"];
        if stop_reason != TOOL_USE && stop_reason != PAUSE_TURN {
            break;
        }
        messages.push(json!({ "role": "assistant", "content": message["content"] }));
        if stop_reason == TOOL_USE {
            messages.push(json!({ "role": "user", "content": tool_results(project, &message) }));
        }
    }
    Ok(Outcome { message, usage })
}

/// Runs every tool call in a response; a failing call is answered with its error.
pub fn tool_results(project: &Project, message: &Value) -> Vec<Value> {
    let calls = message["content"].as_array().into_iter().flatten();
    calls
        .filter(|block| block["type"] == TOOL_USE)
        .map(|call| {
            let name = call["name"].as_str().unwrap_or_default();
            let (content, is_error) = match project.run(name, &call["input"]) {
                Ok(output) => (output, false),
                Err(error) => (format!("Error: {error}"), true),
            };
            json!({ "type": "tool_result", "tool_use_id": call["id"], "content": content, "is_error": is_error })
        })
        .collect()
}
