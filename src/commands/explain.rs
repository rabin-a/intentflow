use crate::commands::{find_intentflow_dir, resolve_file_intent, ResolvedIntent};
use owo_colors::OwoColorize;
use std::env;

pub fn run(file: &str) -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let intentflow_dir = find_intentflow_dir(&cwd)?;

    match resolve_file_intent(&intentflow_dir, file)? {
        ResolvedIntent::Found(name, content) => {
            println!("{} {}", "→".dimmed(), name.dimmed());
            println!();
            println!("{content}");
            Ok(())
        }
        ResolvedIntent::Ambiguous(names) => {
            println!("{} Multiple matches for '{}':", "?".yellow().bold(), file);
            println!();
            for name in &names {
                println!("  {name}");
            }
            println!();
            println!(
                "  Be more specific, or use the full path (e.g. {})",
                "src/main.rs".bold()
            );
            Ok(())
        }
    }
}
