use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum IntentFlowError {
    #[error("not an intentflow project (no .intentflow/ found in {0} or any parent)")]
    NotInitialized(PathBuf),

    #[error(".intentflow/ already exists at {0}")]
    AlreadyInitialized(PathBuf),

    #[error("not a git repository (no .git/ found)")]
    NotGitRepo,

    #[error("no file-intent match for '{0}'")]
    NoIntentMatch(String),

    #[error("document not found: {0}")]
    DocumentNotFound(String),

    #[error("{0}")]
    Io(#[from] std::io::Error),
}
