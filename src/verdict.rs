use serde::Deserialize;
use serde_json::Value;

use crate::Result;
use crate::prompt::{DEFAULT_MODEL, INPUT_PRICE, OUTPUT_PRICE};

const TOKENS_PER_PRICE_UNIT: f64 = 1_000_000.0;
const NOTHING_JUDGED: &str =
    "EXPOSED: the scan failed, but the triage found no failing finding or other failure cause";

#[derive(Deserialize)]
pub struct Verdict {
    pub findings: Vec<Finding>,
    pub failures: Vec<Failure>,
}

#[derive(Deserialize)]
pub struct Finding {
    pub advisory: String,
    pub package: String,
    pub exposed: bool,
    pub reason: String,
}

/// A cause of the failed scan that is not an advisory, such as a pending reboot.
#[derive(Deserialize)]
pub struct Failure {
    pub failure: String,
    pub exposed: bool,
    pub reason: String,
}

impl Verdict {
    /// Reads the last text block; text written before a web fetch comes earlier.
    pub fn from_message(message: &Value) -> Result<Self> {
        let blocks = message["content"].as_array().into_iter().flatten();
        let text = blocks
            .rev()
            .filter(|block| block["type"] == "text")
            .find_map(|block| block["text"].as_str())
            .ok_or("the answer has no text block")?;
        Ok(serde_json::from_str(text)?)
    }

    fn is_empty(&self) -> bool {
        self.findings.is_empty() && self.failures.is_empty()
    }

    /// An empty verdict counts as exposed: the scan failed, so something must be judged.
    pub fn exposed(&self) -> bool {
        self.is_empty()
            || self.findings.iter().any(|finding| finding.exposed)
            || self.failures.iter().any(|failure| failure.exposed)
    }

    pub fn lines(&self) -> Vec<String> {
        if self.is_empty() {
            return vec![NOTHING_JUDGED.to_string()];
        }
        let findings = self.findings.iter().map(|finding| {
            format!(
                "{}: {} ({}) - {}",
                label(finding.exposed),
                finding.advisory,
                finding.package,
                finding.reason
            )
        });
        let failures = self.failures.iter().map(|failure| {
            format!(
                "{}: {} - {}",
                label(failure.exposed),
                failure.failure,
                failure.reason
            )
        });
        findings.chain(failures).collect()
    }
}

fn label(exposed: bool) -> &'static str {
    if exposed { "EXPOSED" } else { "not exposed" }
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
