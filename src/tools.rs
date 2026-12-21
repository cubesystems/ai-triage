use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::{Value, json};

use crate::Result;

pub const LIST_DIRECTORY: &str = "list_directory";
pub const READ_FILE: &str = "read_file";
pub const SEARCH: &str = "search";
pub const SKIPPED_DIRECTORIES: [&str; 6] =
    [".git", "node_modules", "target", "dist", ".output", ".nuxt"];
pub const MAX_TOOL_OUTPUT: usize = 20_000;
pub const WEB_FETCH: &str = "web_fetch";
/// Advisory databases web_fetch may read; subdomains are included.
pub const ADVISORY_DOMAINS: [&str; 3] = ["osv.dev", "github.com", "nvd.nist.gov"];
/// Fetches allowed in one triage, which the API counts as a single turn.
pub const MAX_FETCHES: u32 = 20;
pub const MAX_FETCH_TOKENS: u32 = 10_000;
const TRUNCATED: &str = "\n[truncated]";
const PATH_DESCRIPTION: &str = "Path relative to the project directory";

/// The project tools, which run here, and web_fetch, which the API runs.
pub fn definitions() -> Value {
    let path = json!({ "type": "string", "description": PATH_DESCRIPTION });
    json!([
        {
            "type": "web_fetch_20260318",
            "name": WEB_FETCH,
            "allowed_domains": ADVISORY_DOMAINS,
            "max_uses": MAX_FETCHES,
            "max_content_tokens": MAX_FETCH_TOKENS,
        },
        {
            "name": LIST_DIRECTORY,
            "description": "List the entries of a project directory.",
            "input_schema": {
                "type": "object",
                "properties": { "path": path },
                "required": ["path"],
                "additionalProperties": false,
            },
        },
        {
            "name": READ_FILE,
            "description": "Read a project file.",
            "input_schema": {
                "type": "object",
                "properties": { "path": path },
                "required": ["path"],
                "additionalProperties": false,
            },
        },
        {
            "name": SEARCH,
            "description": format!(
                "Search project files under a path for a regular expression, line by line. Skips {}.",
                SKIPPED_DIRECTORIES.join(", ")
            ),
            "input_schema": {
                "type": "object",
                "properties": { "pattern": { "type": "string" }, "path": path },
                "required": ["pattern", "path"],
                "additionalProperties": false,
            },
        },
    ])
}

/// Read-only access to the files under one directory.
pub struct Project {
    root: PathBuf,
}

impl Project {
    pub fn new(root: &Path) -> Result<Self> {
        Ok(Self {
            root: root.canonicalize()?,
        })
    }

    pub fn run(&self, name: &str, input: &Value) -> Result<String> {
        let path = self.inside(text_field(input, "path")?)?;
        let output = match name {
            LIST_DIRECTORY => list(&path)?,
            READ_FILE => fs::read_to_string(&path)?,
            SEARCH => self.search(text_field(input, "pattern")?, &path)?,
            other => return Err(format!("unknown tool {other}").into()),
        };
        Ok(limited(output))
    }

    /// Resolves a relative path, symlinks included, and refuses anything outside the root.
    pub fn inside(&self, path: &str) -> Result<PathBuf> {
        let resolved = self.root.join(path).canonicalize()?;
        if !resolved.starts_with(&self.root) {
            return Err(format!("{path} is outside the project directory").into());
        }
        Ok(resolved)
    }

    pub fn search(&self, pattern: &str, path: &Path) -> Result<String> {
        let expression = Regex::new(pattern)?;
        let mut files = Vec::new();
        collect_files(path, &mut files)?;
        let matches: Vec<String> = files
            .iter()
            .filter_map(|file| Some((file, fs::read_to_string(file).ok()?)))
            .flat_map(|(file, text)| {
                let relative = file
                    .strip_prefix(&self.root)
                    .unwrap_or(file)
                    .display()
                    .to_string();
                text.lines()
                    .enumerate()
                    .filter(|(_, line)| expression.is_match(line))
                    .map(|(index, line)| format!("{relative}:{}: {line}", index + 1))
                    .collect::<Vec<_>>()
            })
            .collect();
        if matches.is_empty() {
            return Ok("No matches.".to_string());
        }
        Ok(matches.join("\n"))
    }
}

fn text_field<'a>(input: &'a Value, field: &str) -> Result<&'a str> {
    input[field]
        .as_str()
        .ok_or_else(|| format!("{field} is required").into())
}

fn list(directory: &Path) -> Result<String> {
    let mut names = Vec::new();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let suffix = if entry.file_type()?.is_dir() { "/" } else { "" };
        names.push(format!("{}{suffix}", entry.file_name().to_string_lossy()));
    }
    names.sort();
    Ok(names.join("\n"))
}

fn collect_files(path: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    if path.is_file() {
        files.push(path.to_path_buf());
        return Ok(());
    }
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let skipped = SKIPPED_DIRECTORIES.contains(&entry.file_name().to_string_lossy().as_ref());
        let file_type = entry.file_type()?;
        if file_type.is_dir() && !skipped {
            collect_files(&entry.path(), files)?;
        } else if file_type.is_file() {
            files.push(entry.path());
        }
    }
    Ok(())
}

pub fn limited(text: String) -> String {
    if text.len() <= MAX_TOOL_OUTPUT {
        return text;
    }
    let cut = (0..=MAX_TOOL_OUTPUT)
        .rev()
        .find(|index| text.is_char_boundary(*index))
        .unwrap_or(0);
    format!("{}{TRUNCATED}", &text[..cut])
}
