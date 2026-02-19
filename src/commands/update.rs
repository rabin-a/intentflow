use crate::commands::{find_intentflow_dir, git_user_info, insert_entry_after_header};
use chrono::Local;
use dialoguer::Input;
use owo_colors::OwoColorize;
use std::env;
use std::fs;

pub fn run_timeline(
    change: Option<String>,
    reason: Option<String>,
    impact: Option<String>,
) -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let intentflow_dir = find_intentflow_dir(&cwd)?;
    let timeline_path = intentflow_dir.join("timeline.md");

    // Get values: from flags or interactive prompts
    let change = match change {
        Some(c) => c,
        None => Input::new().with_prompt("What changed?").interact_text()?,
    };

    let reason = match reason {
        Some(r) => r,
        None => Input::new()
            .with_prompt("Why did it change?")
            .interact_text()?,
    };

    let impact = match impact {
        Some(i) => i,
        None => Input::new()
            .with_prompt("What does it impact?")
            .interact_text()?,
    };

    let date = Local::now().format("%Y-%m-%d").to_string();
    let author = git_user_info().unwrap_or_default();
    let author_line = if author.is_empty() {
        String::new()
    } else {
        format!("\n- **Author:** {author}")
    };
    let entry = format!(
        "\n## {date}\n- **Change:** {change}\n- **Reason:** {reason}\n- **Impact:** {impact}{author_line}\n"
    );

    // Read existing content and insert after the header
    let content = if timeline_path.exists() {
        fs::read_to_string(&timeline_path)?
    } else {
        String::from("# Timeline\n")
    };

    let new_content = insert_entry_after_header(&content, &entry);
    fs::write(&timeline_path, new_content)?;

    println!(
        "{} Timeline entry added for {}",
        "✓".green().bold(),
        date.bold()
    );

    Ok(())
}
