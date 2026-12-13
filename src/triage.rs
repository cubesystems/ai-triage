use serde_json::{Value, json};

use crate::Result;
use crate::api::Client;
use crate::prompt::{MAX_TOKENS, first_message, verdict_schema};
use crate::tools::{Project, definitions};
use crate::verdict::Usage;

pub const MAX_ITERATIONS: usize = 30;
const TOOL_USE: &str = "tool_use";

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
    for _ in 0..MAX_ITERATIONS {
        message = client.create_message(&json!({
            "model": model,
            "max_tokens": MAX_TOKENS,
            "system": system,
            "tools": tools,
            "output_config": output_config,
            "messages": messages,
        }))?;
        usage.add(&message);
        if message["stop_reason"] != TOOL_USE {
            break;
        }
        messages.push(json!({ "role": "assistant", "content": message["content"] }));
        messages.push(json!({ "role": "user", "content": tool_results(project, &message) }));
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
