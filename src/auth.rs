use std::{collections::HashMap, path::Path, time::Duration};

use anyhow::Context;
use oauth2::{
    AuthUrl, ClientId, ClientSecret, CsrfToken, PkceCodeChallenge, RedirectUrl, Scope, TokenUrl,
    basic::BasicClient,
};
use tiny_http::Response;

use crate::config::GoogleConfig;

#[derive(serde::Serialize, serde::Deserialize)]
struct Tokens {
    acceess_token: String,
    refresh_token: String,
    expires_at: u64,
}

impl Tokens {
    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Tokens> {
        let tokens = std::fs::read_to_string(path).context("Failed to read saved credentials")?;
        let tokens: Tokens = serde_json::from_str(&tokens)?;

        Ok(tokens)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        let json = serde_json::to_string_pretty(self)?;

        Ok(std::fs::write(path, json)?)
    }
}

pub fn authorize(config: &GoogleConfig) -> anyhow::Result<()> {
    const AUTH_URI: &str = "https://accounts.google.com/o/oauth2/auth";
    const TOKEN_URI: &str = "https://oauth2.googleapis.com/token";

    const GOOGLE_TASKS_AUTH_SCOPE: &str = "https://www.googleapis.com/auth/tasks";

    const SOCKET_ADDR: &str = "127.0.0.1:0";
    const TIMEOUT_SECS: u64 = 120;

    let http = tiny_http::Server::http(SOCKET_ADDR).map_err(anyhow::Error::from_boxed)?;
    let port = http
        .server_addr()
        .to_ip()
        .ok_or_else(|| anyhow::anyhow!("Failed to get HTTP listener socket"))?
        .port();

    let http_url = format!("http://localhost:{port}");
    let redirect_url = RedirectUrl::new(http_url.clone())?;

    let client = BasicClient::new(ClientId::new(config.client_id.to_string()))
        .set_client_secret(ClientSecret::new(config.client_secret.to_string()))
        .set_auth_uri(AuthUrl::new(AUTH_URI.to_string()).unwrap())
        .set_token_uri(TokenUrl::new(TOKEN_URI.to_string()).unwrap())
        .set_redirect_uri(redirect_url);

    let (pkce_challange, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

    let (auth_url, crsf_token) = client
        .authorize_url(CsrfToken::new_random)
        .add_scope(Scope::new(GOOGLE_TASKS_AUTH_SCOPE.to_string()))
        .set_pkce_challenge(pkce_challange)
        .url();

    println!(
        "Browse to {} and authorize connection to continue...",
        auth_url
    );

    let request = http
        .recv_timeout(Duration::from_secs(TIMEOUT_SECS))
        .unwrap()
        .expect("Timed out");

    let callback_url = url::Url::parse(&format!("{http_url}{}", request.url()))?;

    request.respond(Response::from_string("You can close this tab"))?;

    let params: HashMap<String, String> = callback_url.query_pairs().into_owned().collect();

    let state = params.get("state");
    let code = params.get("code");

    println!("state: {}\ncode: {}", state.unwrap(), code.unwrap());

    todo!();
}

pub fn get_access_token() -> anyhow::Result<String> {
    // read, check/refresh, save, return
    todo!()
}

fn receive_callback() {
    todo!()
}

fn refresh_tokens() {
    todo!()
}
