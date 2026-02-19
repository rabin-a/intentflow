use crate::commands::find_intentflow_dir;
use owo_colors::OwoColorize;
use std::env;
use std::fs;

pub fn run() -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let intentflow_dir = find_intentflow_dir(&cwd)?;

    // Print current state
    let state_path = intentflow_dir.join("current-state.md");
    if state_path.exists() {
        let content = fs::read_to_string(&state_path)?;
        println!("{}", "Current State".bold().underline());
        println!();
        println!("{content}");
    } else {
        println!("{} No current-state.md found", "!".yellow().bold());
    }

    // Print recent timeline entries (last 5)
    let timeline_path = intentflow_dir.join("timeline.md");
    if timeline_path.exists() {
        let content = fs::read_to_string(&timeline_path)?;
        let recent = extract_recent_entries(&content, 5);

        if !recent.is_empty() {
            println!("{}", "Recent Timeline".bold().underline());
            println!();
            println!("{recent}");
        }
    }

    Ok(())
}

/// Extract the N most recent `## YYYY-MM-DD` sections from the timeline.
fn extract_recent_entries(content: &str, max: usize) -> String {
    let mut entries = Vec::new();
    let mut current_entry = String::new();
    let mut in_entry = false;

    for line in content.lines() {
        if line.starts_with("## ") && line.len() >= 13 {
            // Looks like a date heading
            if in_entry && !current_entry.trim().is_empty() {
                entries.push(current_entry.clone());
            }
            current_entry = format!("{line}\n");
            in_entry = true;
        } else if in_entry {
            current_entry.push_str(line);
            current_entry.push('\n');
        }
    }

    if in_entry && !current_entry.trim().is_empty() {
        entries.push(current_entry);
    }

    entries.into_iter().take(max).collect::<Vec<_>>().join("\n")
}
