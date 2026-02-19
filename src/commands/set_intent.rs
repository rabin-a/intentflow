use crate::commands::{file_path_to_intent_name, find_intentflow_dir};
use std::env;
use std::fs;

pub fn run(file: &str, text: &str) -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let intentflow_dir = find_intentflow_dir(&cwd)?;
    let intents_dir = intentflow_dir.join("file-intents");

    if !intents_dir.is_dir() {
        fs::create_dir_all(&intents_dir)?;
    }

    let intent_name = file_path_to_intent_name(file);
    let intent_path = intents_dir.join(&intent_name);

    let content = format!("# File Intent: `{file}`\n\n## Purpose\n\n{text}\n");

    let existed = intent_path.exists();
    fs::write(&intent_path, content)?;

    if existed {
        eprintln!("updated {intent_name}");
    } else {
        eprintln!("created {intent_name}");
    }

    Ok(())
}
