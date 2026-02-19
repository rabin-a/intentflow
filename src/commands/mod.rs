pub mod append_timeline;
pub mod architecture;
pub mod explain;
pub mod get_intent;
pub mod hook;
pub mod init;
pub mod load;
pub mod scan;
pub mod set_intent;
pub mod skill;
pub mod status;
pub mod update;
pub mod validate;
pub mod vision;

use crate::error::IntentFlowError;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Walk up from `start` looking for `.intentflow/` directory.
pub fn find_intentflow_dir(start: &Path) -> Result<PathBuf, IntentFlowError> {
    let mut current = start.to_path_buf();
    loop {
        let candidate = current.join(".intentflow");
        if candidate.is_dir() {
            return Ok(candidate);
        }
        if !current.pop() {
            return Err(IntentFlowError::NotInitialized(start.to_path_buf()));
        }
    }
}

/// Walk up from `start` looking for `.git/` directory, return its parent.
pub fn find_project_root(start: &Path) -> Result<PathBuf, IntentFlowError> {
    let mut current = start.to_path_buf();
    loop {
        let candidate = current.join(".git");
        if candidate.exists() {
            return Ok(current);
        }
        if !current.pop() {
            return Err(IntentFlowError::NotGitRepo);
        }
    }
}

/// Convert a file path like `src/main.rs` to the file-intent name `src--main.rs.md`.
pub fn file_path_to_intent_name(path: &str) -> String {
    format!("{}.md", path.replace('/', "--"))
}

/// Result of resolving a file-intent query.
pub enum ResolvedIntent {
    /// Exactly one match: (display_name, content)
    Found(String, String),
    /// Multiple matches: list of display names
    Ambiguous(Vec<String>),
}

/// Resolve a file query to a file-intent document.
/// Tries exact match first, then fuzzy match.
pub fn resolve_file_intent(
    intentflow_dir: &Path,
    file: &str,
) -> Result<ResolvedIntent, IntentFlowError> {
    let intents_dir = intentflow_dir.join("file-intents");

    if !intents_dir.is_dir() {
        return Err(IntentFlowError::NoIntentMatch(file.to_string()));
    }

    // Try exact match first
    let exact_name = file_path_to_intent_name(file);
    let exact_path = intents_dir.join(&exact_name);
    if exact_path.exists() {
        let content = fs::read_to_string(&exact_path).map_err(IntentFlowError::Io)?;
        return Ok(ResolvedIntent::Found(exact_name, content));
    }

    // Fuzzy match: find intent files whose name contains the query
    let query = file.replace(['/', '\\'], "--").to_lowercase();

    let mut matches: Vec<_> = fs::read_dir(&intents_dir)
        .map_err(IntentFlowError::Io)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_lowercase();
            name.contains(&query) || query.contains(&name.replace(".md", ""))
        })
        .collect();

    matches.sort_by_key(|e| e.file_name());

    match matches.len() {
        0 => Err(IntentFlowError::NoIntentMatch(file.to_string())),
        1 => {
            let name = matches[0].file_name().to_string_lossy().to_string();
            let content = fs::read_to_string(matches[0].path()).map_err(IntentFlowError::Io)?;
            Ok(ResolvedIntent::Found(name, content))
        }
        _ => {
            let names = matches
                .iter()
                .map(|m| {
                    m.file_name()
                        .to_string_lossy()
                        .replace(".md", "")
                        .replace("--", "/")
                })
                .collect();
            Ok(ResolvedIntent::Ambiguous(names))
        }
    }
}

/// Insert an entry right after the header comment block in timeline.md.
pub fn insert_entry_after_header(content: &str, entry: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();

    // Find the end of the header/comment block
    let mut insert_at = 0;
    let mut in_comment = false;

    for (i, line) in lines.iter().enumerate() {
        if line.starts_with("# Timeline") {
            insert_at = i + 1;
            continue;
        }
        if line.starts_with("<!--") {
            in_comment = true;
            insert_at = i + 1;
        }
        if in_comment {
            insert_at = i + 1;
            if line.contains("-->") {
                in_comment = false;
            }
        } else if !line.trim().is_empty() && !line.starts_with('#') {
            break;
        }
    }

    let mut result = String::new();
    for (i, line) in lines.iter().enumerate() {
        result.push_str(line);
        result.push('\n');
        if i + 1 == insert_at {
            result.push_str(entry);
        }
    }

    // If we never found a good insertion point, append
    if insert_at == 0 {
        result.push_str(entry);
    }

    result
}

/// Get "Name <email>" from git config, if available.
pub fn git_user_info() -> Option<String> {
    let name = Command::new("git")
        .args(["config", "user.name"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())?;

    let email = Command::new("git")
        .args(["config", "user.email"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());

    match email {
        Some(e) if !e.is_empty() => Some(format!("{name} <{e}>")),
        _ => Some(name),
    }
}
