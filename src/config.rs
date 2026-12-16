use std::path::{Path, PathBuf};

use anyhow::Context;
use directories::ProjectDirs;

/// Application's user facing configuration
#[derive(Clone, serde::Deserialize)]
pub struct Config {
    /// Set up Google authorization
    pub google: GoogleConfig,
    /// Configure Gemini access and behavior
    pub gemini: GeminiConfig,
}

/// Google authorization configuration.
#[derive(Clone, serde::Deserialize)]
pub struct GoogleConfig {
    /// OAuth2 client identifier.
    pub client_id: String,
    /// OAuth2 client secret.
    pub client_secret: String,
}

/// Gemini access and behavior configuration.
#[derive(Clone, serde::Deserialize)]
pub struct GeminiConfig {
    /// Gemini access token.
    pub gemini_token: String,
    /// Model used to decide on emojis.
    pub model: String,
    /// Instructions for picking up the emojis.
    pub prompt: String,
}

impl Config {
    pub fn new() -> Self {
        Config {
            google: GoogleConfig {
                client_id: "".to_string(),
                client_secret: "".to_string(),
            },
            gemini: GeminiConfig {
                gemini_token: "".to_string(),
                model: "".to_string(),
                prompt: "".to_string(),
            },
        }
    }

    /// Loads the configuration from the given path.
    pub fn load(path: impl AsRef<Path>) -> Result<Config, anyhow::Error> {
        let config =
            std::fs::read_to_string(path).context("Failed to read the configuration file")?;

        Ok(toml::from_str(&config)?)
    }
}

/// Get default configuration file path.
pub fn get_config_path() -> anyhow::Result<PathBuf> {
    get_project_dirs()
        .map(|dirs| dirs.config_dir().join("config.toml"))
        .context("Failed to determine config path")
}

/// Get default credentials file path.
pub fn get_credentials_path() -> anyhow::Result<PathBuf> {
    get_project_dirs()
        .map(|dirs| dirs.data_local_dir().join("credentials.json"))
        .context("Failed to determine credentials path")
}

fn get_project_dirs() -> anyhow::Result<ProjectDirs> {
    ProjectDirs::from("com", "ezioleq", "gotaji").context("Failed to determine project directories")
}
