use crate::commands::find_intentflow_dir;
use std::env;
use std::fs;

const REQUIRED_FILES: &[&str] = &[
    "vision.md",
    "architecture.md",
    "current-state.md",
    "timeline.md",
    "known-issues.md",
    "config.json",
];

pub fn run() -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let intentflow_dir = find_intentflow_dir(&cwd)?;

    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    // Check required files exist
    for file in REQUIRED_FILES {
        let path = intentflow_dir.join(file);
        if !path.exists() {
            errors.push(format!("missing required file: {file}"));
        }
    }

    // Check config.json is valid JSON
    let config_path = intentflow_dir.join("config.json");
    if config_path.exists() {
        let content = fs::read_to_string(&config_path)?;
        if serde_json::from_str::<serde_json::Value>(&content).is_err() {
            errors.push("config.json is not valid JSON".to_string());
        }
    }

    // Check file-intents directory
    let intents_dir = intentflow_dir.join("file-intents");
    if !intents_dir.is_dir() {
        warnings.push("file-intents/ directory missing".to_string());
    } else {
        // Check naming conventions
        for entry in fs::read_dir(&intents_dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.ends_with(".md") {
                warnings.push(format!("file-intent '{name}' should end with .md"));
            }
            if name.contains('/') || name.contains('\\') {
                warnings.push(format!(
                    "file-intent '{name}' should use -- instead of path separators"
                ));
            }
        }

        // Check for placeholder-only content
        for entry in fs::read_dir(&intents_dir)? {
            let entry = entry?;
            if entry.path().extension().is_none_or(|e| e != "md") {
                continue;
            }
            let content = fs::read_to_string(entry.path())?;
            let non_template_lines = content
                .lines()
                .filter(|l| {
                    let trimmed = l.trim();
                    !trimmed.is_empty()
                        && !trimmed.starts_with('#')
                        && !trimmed.starts_with("<!--")
                        && !trimmed.starts_with("-->")
                        && !trimmed.contains("-->")
                        && trimmed != "-"
                })
                .count();
            if non_template_lines == 0 {
                let name = entry.file_name().to_string_lossy().to_string();
                warnings.push(format!(
                    "file-intent '{name}' has only template placeholders"
                ));
            }
        }
    }

    // Print results
    if errors.is_empty() && warnings.is_empty() {
        println!("ok");
        return Ok(());
    }

    for e in &errors {
        println!("error: {e}");
    }
    for w in &warnings {
        println!("warning: {w}");
    }

    if !errors.is_empty() {
        std::process::exit(1);
    }

    Ok(())
}
