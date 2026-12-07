use std::path::Path;

use anyhow::Context;

/// Application's user facing configuration
#[derive(serde::Deserialize)]
pub struct Config {
    /// Set up Google authorization
    pub google: GoogleConfig,
    /// Configure Gemini access and behavior
    pub gemini: GeminiConfig,
}

/// Google authorization configuration.
#[derive(serde::Deserialize)]
pub struct GoogleConfig {
    /// OAuth2 client identifier.
    pub client_id: String,
    /// OAuth2 client secret.
    pub client_secret: String,
}

/// Gemini access and behavior configuration.
#[derive(serde::Deserialize)]
pub struct GeminiConfig {
    /// Gemini access token.
    pub gemini_token: String,
    /// Model used to decide on emojis.
    pub model: String,
    /// Instructions for picking up the emojis.
    pub prompt: String,
}

impl Config {
    /// Loads the configuration from the given path.
    pub fn load(path: impl AsRef<Path>) -> Result<Config, anyhow::Error> {
        let config =
            std::fs::read_to_string(path).context("Failed to read the configuration file")?;

        Ok(toml::from_str(&config)?)
    }
}
