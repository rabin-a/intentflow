use crate::commands::find_project_root;
use crate::templates;
use owo_colors::OwoColorize;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const MARKER_START: &str = "<!-- intentflow-skill start -->";
const MARKER_END: &str = "<!-- intentflow-skill end -->";

struct Target {
    path: &'static str,
    tool: &'static str,
}

const TARGETS: &[Target] = &[
    Target {
        path: "CLAUDE.md",
        tool: "claude",
    },
    Target {
        path: ".cursorrules",
        tool: "cursor",
    },
    Target {
        path: ".github/copilot-instructions.md",
        tool: "copilot",
    },
    Target {
        path: "CONVENTIONS.md",
        tool: "aider",
    },
];

pub fn install(only: Option<&str>) -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let root = find_project_root(&cwd)?;

    let skill_block = format!("{MARKER_START}\n{}{MARKER_END}\n", templates::SKILL);

    let targets: Vec<&Target> = match only {
        Some(tool) => {
            let t = TARGETS.iter().find(|t| t.tool == tool);
            match t {
                Some(t) => vec![t],
                None => {
                    let valid: Vec<&str> = TARGETS.iter().map(|t| t.tool).collect();
                    anyhow::bail!(
                        "unknown tool '{}'. Valid options: {}",
                        tool,
                        valid.join(", ")
                    );
                }
            }
        }
        None => {
            // Check which config files already exist
            let existing: Vec<&Target> = TARGETS
                .iter()
                .filter(|t| resolve_path(&root, t.path).exists())
                .collect();

            if existing.is_empty() {
                // None exist: create all of them
                TARGETS.iter().collect()
            } else {
                // Some exist: update existing + always ensure CLAUDE.md
                let mut targets = existing;
                let claude = &TARGETS[0]; // CLAUDE.md
                if !targets.iter().any(|t| t.tool == "claude") {
                    targets.push(claude);
                }
                targets
            }
        }
    };

    let mut installed = 0;

    for target in &targets {
        let path = resolve_path(&root, target.path);

        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)?;
            }
        }

        if path.exists() {
            let content = fs::read_to_string(&path)?;
            if content.contains(MARKER_START) {
                // Already installed — replace in place (idempotent)
                let updated = replace_between_markers(&content, &skill_block);
                fs::write(&path, updated)?;
                eprintln!("{} {} (updated)", "~".dimmed(), target.path.dimmed());
                installed += 1;
                continue;
            }
            // Append to existing file
            let mut new_content = content;
            if !new_content.ends_with('\n') {
                new_content.push('\n');
            }
            new_content.push('\n');
            new_content.push_str(&skill_block);
            fs::write(&path, new_content)?;
        } else {
            // Create new file with skill content
            fs::write(&path, &skill_block)?;
        }

        eprintln!("{} {}", "+".green().bold(), target.path.bold());
        installed += 1;
    }

    eprintln!();
    eprintln!(
        "{} Skill installed into {} config file{}",
        "ok".green().bold(),
        installed,
        if installed == 1 { "" } else { "s" }
    );

    Ok(())
}

pub fn uninstall() -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let root = find_project_root(&cwd)?;

    let mut removed = 0;

    for target in TARGETS {
        let path = resolve_path(&root, target.path);
        if !path.exists() {
            continue;
        }

        let content = fs::read_to_string(&path)?;
        if !content.contains(MARKER_START) {
            continue;
        }

        let cleaned = remove_between_markers(&content);
        if cleaned.trim().is_empty() {
            fs::remove_file(&path)?;
            eprintln!("{} {} (deleted)", "-".red().bold(), target.path.dimmed());
        } else {
            fs::write(&path, cleaned)?;
            eprintln!("{} {} (cleaned)", "-".red().bold(), target.path.dimmed());
        }
        removed += 1;
    }

    if removed == 0 {
        eprintln!(
            "{} No config files contained intentflow skill",
            "!".yellow().bold()
        );
    } else {
        eprintln!();
        eprintln!(
            "{} Skill removed from {} config file{}",
            "ok".green().bold(),
            removed,
            if removed == 1 { "" } else { "s" }
        );
    }

    Ok(())
}

fn resolve_path(root: &Path, relative: &str) -> PathBuf {
    root.join(relative)
}

fn replace_between_markers(content: &str, replacement: &str) -> String {
    let mut result = String::new();
    let mut skip = false;
    let mut replaced = false;

    for line in content.lines() {
        if line.contains(MARKER_START) {
            skip = true;
            result.push_str(replacement);
            replaced = true;
            continue;
        }
        if line.contains(MARKER_END) {
            skip = false;
            continue;
        }
        if !skip {
            result.push_str(line);
            result.push('\n');
        }
    }

    if !replaced {
        result.push_str(replacement);
    }

    result
}

fn remove_between_markers(content: &str) -> String {
    let mut result = String::new();
    let mut skip = false;

    for line in content.lines() {
        if line.contains(MARKER_START) {
            skip = true;
            continue;
        }
        if line.contains(MARKER_END) {
            skip = false;
            continue;
        }
        if !skip {
            result.push_str(line);
            result.push('\n');
        }
    }

    result
}
