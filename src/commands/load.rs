use crate::commands::find_intentflow_dir;
use serde::Serialize;
use std::env;
use std::fs;

const DOCUMENTS: &[(&str, &str)] = &[
    ("vision", "vision.md"),
    ("architecture", "architecture.md"),
    ("current-state", "current-state.md"),
    ("timeline", "timeline.md"),
    ("known-issues", "known-issues.md"),
];

pub fn run(format: &str) -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let intentflow_dir = find_intentflow_dir(&cwd)?;

    match format {
        "json" => output_json(&intentflow_dir)?,
        _ => output_markdown(&intentflow_dir)?,
    }

    Ok(())
}

fn output_markdown(intentflow_dir: &std::path::Path) -> anyhow::Result<()> {
    println!("<intentflow-context>");
    println!();

    for (name, filename) in DOCUMENTS {
        let path = intentflow_dir.join(filename);
        if path.exists() {
            let content = fs::read_to_string(&path)?;
            println!("<document name=\"{name}\">");
            print!("{content}");
            if !content.ends_with('\n') {
                println!();
            }
            println!("</document>");
            println!();
        }
    }

    // Include file intents
    let intents_dir = intentflow_dir.join("file-intents");
    if intents_dir.is_dir() {
        let mut entries: Vec<_> = fs::read_dir(&intents_dir)?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "md"))
            .collect();
        entries.sort_by_key(|e| e.file_name());

        for entry in entries {
            let filename = entry.file_name();
            let name = filename.to_string_lossy();
            let content = fs::read_to_string(entry.path())?;
            println!("<document name=\"file-intent:{name}\">");
            print!("{content}");
            if !content.ends_with('\n') {
                println!();
            }
            println!("</document>");
            println!();
        }
    }

    println!("</intentflow-context>");
    Ok(())
}

#[derive(Serialize)]
struct JsonOutput {
    documents: Vec<JsonDocument>,
    file_intents: Vec<JsonDocument>,
}

#[derive(Serialize)]
struct JsonDocument {
    name: String,
    content: String,
}

fn output_json(intentflow_dir: &std::path::Path) -> anyhow::Result<()> {
    let mut documents = Vec::new();

    for (name, filename) in DOCUMENTS {
        let path = intentflow_dir.join(filename);
        if path.exists() {
            let content = fs::read_to_string(&path)?;
            documents.push(JsonDocument {
                name: name.to_string(),
                content,
            });
        }
    }

    let mut file_intents = Vec::new();
    let intents_dir = intentflow_dir.join("file-intents");
    if intents_dir.is_dir() {
        let mut entries: Vec<_> = fs::read_dir(&intents_dir)?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "md"))
            .collect();
        entries.sort_by_key(|e| e.file_name());

        for entry in entries {
            let filename = entry.file_name();
            let name = filename.to_string_lossy().to_string();
            let content = fs::read_to_string(entry.path())?;
            file_intents.push(JsonDocument { name, content });
        }
    }

    let output = JsonOutput {
        documents,
        file_intents,
    };

    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
