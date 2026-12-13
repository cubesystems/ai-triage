use std::path::PathBuf;

use crate::Result;

pub const INSTRUCTIONS_FLAG: &str = "--instructions";
pub const USAGE: &str = "Usage: ai-triage [--instructions <file>] <scanner output>, run from the scanned project directory";

pub struct Args {
    pub report: PathBuf,
    /// Overrides the project's own instructions file.
    pub instructions: Option<PathBuf>,
}

impl Args {
    /// Parses the arguments after the program name.
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self> {
        let mut args = args.into_iter();
        let mut report = None;
        let mut instructions = None;
        while let Some(arg) = args.next() {
            if arg == INSTRUCTIONS_FLAG {
                instructions = Some(args.next().ok_or(USAGE)?.into());
                continue;
            }
            if report.replace(PathBuf::from(arg)).is_some() {
                return Err(USAGE.into());
            }
        }
        Ok(Self {
            report: report.ok_or(USAGE)?,
            instructions,
        })
    }
}
