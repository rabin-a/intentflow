use crate::commands::{find_intentflow_dir, git_user_info, insert_entry_after_header};
use chrono::Local;
use std::env;
use std::fs;

pub fn run(entry_text: &str) -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let intentflow_dir = find_intentflow_dir(&cwd)?;
    let timeline_path = intentflow_dir.join("timeline.md");

    let date = Local::now().format("%Y-%m-%d").to_string();
    let author = git_user_info().unwrap_or_default();
    let author_part = if author.is_empty() {
        String::new()
    } else {
        format!(" ({author})")
    };

    let entry = format!("\n## {date}\n- {entry_text}{author_part}\n");

    let content = if timeline_path.exists() {
        fs::read_to_string(&timeline_path)?
    } else {
        String::from("# Timeline\n")
    };

    let new_content = insert_entry_after_header(&content, &entry);
    fs::write(&timeline_path, new_content)?;

    eprintln!("appended timeline entry for {date}");
    Ok(())
}
