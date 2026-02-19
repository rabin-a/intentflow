use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub version: String,
    #[serde(default = "default_format")]
    pub default_load_format: String,
}

fn default_format() -> String {
    "markdown".to_string()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_string(),
            default_load_format: default_format(),
        }
    }
}

impl Config {
    #[allow(dead_code)]
    pub fn load(intentflow_dir: &Path) -> anyhow::Result<Self> {
        let config_path = intentflow_dir.join("config.json");
        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            Ok(serde_json::from_str(&content)?)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self, intentflow_dir: &Path) -> anyhow::Result<()> {
        let config_path = intentflow_dir.join("config.json");
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(config_path, content)?;
        Ok(())
    }
}
