use crate::commands::{find_intentflow_dir, resolve_file_intent, ResolvedIntent};
use crate::error::IntentFlowError;
use std::env;

pub fn run(file: &str) -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let intentflow_dir = find_intentflow_dir(&cwd)?;

    match resolve_file_intent(&intentflow_dir, file)? {
        ResolvedIntent::Found(_name, content) => {
            print!("{content}");
            Ok(())
        }
        ResolvedIntent::Ambiguous(names) => Err(IntentFlowError::NoIntentMatch(format!(
            "{} (ambiguous: {})",
            file,
            names.join(", ")
        ))
        .into()),
    }
}
