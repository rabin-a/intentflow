use crate::commands::find_intentflow_dir;
use crate::error::IntentFlowError;
use std::env;
use std::fs;

pub fn get() -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let intentflow_dir = find_intentflow_dir(&cwd)?;
    let path = intentflow_dir.join("vision.md");

    if !path.exists() {
        return Err(IntentFlowError::DocumentNotFound("vision.md".to_string()).into());
    }

    let content = fs::read_to_string(&path)?;
    print!("{content}");
    Ok(())
}

pub fn update(patch: &str) -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let intentflow_dir = find_intentflow_dir(&cwd)?;
    let path = intentflow_dir.join("vision.md");

    if !path.exists() {
        return Err(IntentFlowError::DocumentNotFound("vision.md".to_string()).into());
    }

    let mut content = fs::read_to_string(&path)?;
    if !content.ends_with('\n') {
        content.push('\n');
    }
    content.push('\n');
    content.push_str(patch);
    content.push('\n');

    fs::write(&path, content)?;
    eprintln!("updated vision.md");
    Ok(())
}
