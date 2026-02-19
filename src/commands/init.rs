use crate::config::Config;
use crate::error::IntentFlowError;
use crate::templates;
use owo_colors::OwoColorize;
use std::env;
use std::fs;
use std::path::Path;

pub fn run() -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let intentflow_dir = cwd.join(".intentflow");

    if intentflow_dir.exists() {
        return Err(IntentFlowError::AlreadyInitialized(intentflow_dir).into());
    }

    fs::create_dir(&intentflow_dir)?;
    fs::create_dir(intentflow_dir.join("file-intents"))?;

    let files: &[(&str, &str)] = &[
        ("vision.md", templates::VISION),
        ("architecture.md", templates::ARCHITECTURE),
        ("current-state.md", templates::CURRENT_STATE),
        ("timeline.md", templates::TIMELINE),
        ("known-issues.md", templates::KNOWN_ISSUES),
        (
            "file-intents/src--example.rs.md",
            templates::FILE_INTENT_EXAMPLE,
        ),
    ];

    for (name, content) in files {
        let path = intentflow_dir.join(name);
        fs::write(&path, content)?;
    }

    Config::default().save(&intentflow_dir)?;
    write_gitignore(&intentflow_dir)?;

    println!(
        "{} Created .intentflow/ with template files",
        "✓".green().bold()
    );
    println!();
    println!("  Files created:");
    for (name, _) in files {
        println!("    {}", format!(".intentflow/{name}").dimmed());
    }
    println!("    {}", ".intentflow/config.json".dimmed());
    println!();
    println!(
        "  Next: edit the templates to describe your project, then run {}",
        "intentflow load".bold()
    );

    Ok(())
}

fn write_gitignore(intentflow_dir: &Path) -> anyhow::Result<()> {
    // .intentflow should be committed — it's the whole point.
    // But we add a gitignore for any local-only files.
    let content = "# Local overrides (not committed)\n*.local\n";
    fs::write(intentflow_dir.join(".gitignore"), content)?;
    Ok(())
}
