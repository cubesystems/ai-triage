pub mod api;
pub mod args;
pub mod prompt;
pub mod tools;
pub mod triage;
pub mod verdict;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
