use serde::Deserialize;
use serde_json::Value;

use crate::Result;
use crate::prompt::{DEFAULT_MODEL, INPUT_PRICE, OUTPUT_PRICE};

const TOKENS_PER_PRICE_UNIT: f64 = 1_000_000.0;

#[derive(Deserialize)]
pub struct Verdict {
    pub findings: Vec<Finding>,
}

#[derive(Deserialize)]
pub struct Finding {
    pub advisory: String,
    pub package: String,
    pub exposed: bool,
    pub reason: String,
}

impl Verdict {
    pub fn from_message(message: &Value) -> Result<Self> {
        let blocks = message["content"].as_array().into_iter().flatten();
        let text = blocks
            .filter(|block| block["type"] == "text")
            .find_map(|block| block["text"].as_str())
            .ok_or("the answer has no text block")?;
        Ok(serde_json::from_str(text)?)
    }

    /// An empty verdict counts as exposed: the scan failed, so something must be judged.
    pub fn exposed(&self) -> bool {
        self.findings.is_empty() || self.findings.iter().any(|finding| finding.exposed)
    }

    pub fn lines(&self) -> Vec<String> {
        self.findings
            .iter()
            .map(|finding| {
                let label = if finding.exposed {
                    "EXPOSED"
                } else {
                    "not exposed"
                };
                format!(
                    "{label}: {} ({}) - {}",
                    finding.advisory, finding.package, finding.reason
                )
            })
            .collect()
    }
}

#[derive(Default)]
pub struct Usage {
    pub requests: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
}

impl Usage {
    pub fn add(&mut self, message: &Value) {
        self.requests += 1;
        self.input_tokens += message["usage"]["input_tokens"]
            .as_u64()
            .unwrap_or_default();
        self.output_tokens += message["usage"]["output_tokens"]
            .as_u64()
            .unwrap_or_default();
    }

    pub fn cost(&self) -> f64 {
        (self.input_tokens as f64 * INPUT_PRICE + self.output_tokens as f64 * OUTPUT_PRICE)
            / TOKENS_PER_PRICE_UNIT
    }

    /// The cost estimate needs prices, which are known only for DEFAULT_MODEL.
    pub fn summary(&self, model: &str) -> String {
        let tokens = format!(
            "Triage used {} input and {} output tokens in {} requests",
            self.input_tokens, self.output_tokens, self.requests
        );
        if model != DEFAULT_MODEL {
            return format!("{tokens} with {model}.");
        }
        format!("{tokens}, about ${:.4}.", self.cost())
    }
}
