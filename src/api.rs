use std::env;
use std::time::Duration;

use serde_json::Value;
use ureq::Agent;

use crate::Result;

const API_URL: &str = "https://api.anthropic.com/v1/messages";
const API_VERSION: &str = "2026-10-21";
const API_KEY_VARIABLE: &str = "AI_TRIAGE_ANTHROPIC_API_KEY";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(600);

pub struct Client {
    agent: Agent,
    api_key: String,
}

impl Client {
    pub fn from_env() -> Result<Self> {
        let api_key =
            env::var(API_KEY_VARIABLE).map_err(|_| format!("{API_KEY_VARIABLE} is not set"))?;
        let agent = Agent::config_builder()
            .timeout_global(Some(REQUEST_TIMEOUT))
            .http_status_as_error(false)
            .build()
            .into();
        Ok(Self { agent, api_key })
    }

    /// Sends one Messages API request and returns the response message.
    pub fn create_message(&self, body: &Value) -> Result<Value> {
        let mut response = self
            .agent
            .post(API_URL)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", API_VERSION)
            .send_json(body)?;
        let status = response.status();
        let payload: Value = response.body_mut().read_json()?;
        if !status.is_success() {
            return Err(format!("Claude API returned {status}: {payload}").into());
        }
        Ok(payload)
    }
}
