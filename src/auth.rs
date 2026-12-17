use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Ok};
use colored::Colorize;
use log::debug;
use oauth2::{
    AccessToken, AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, EndpointNotSet,
    EndpointSet, PkceCodeChallenge, RedirectUrl, RefreshToken, RevocationUrl, Scope, TokenResponse,
    TokenUrl, basic::BasicClient,
};
use serde::{Deserialize, Serialize};
use tiny_http::Response;

use crate::config::GoogleConfig;

/// Authorization data, contains sensitive tokens.
#[derive(Debug, Serialize, Deserialize)]
struct Tokens {
    /// JWT access token.
    access_token: String,

    /// Refresh token.
    refresh_token: Option<String>,

    /// Unix-based timestamp at which the token expires (in seconds).
    expires_at: Option<u64>,
}

/// Google OAuth client with defined endpoints: auth, revocation, token.
type GoogleOAuthClient =
    BasicClient<EndpointSet, EndpointNotSet, EndpointNotSet, EndpointSet, EndpointSet>;

impl Tokens {
    /// Constructs a new credentials set.
    pub fn new(
        access_token: &AccessToken,
        refresh_token: Option<&RefreshToken>,
        expires_in: Option<Duration>,
    ) -> anyhow::Result<Self> {
        Ok(Tokens {
            access_token: access_token.secret().to_owned(),
            refresh_token: refresh_token.map(|r| r.secret().to_owned()),
            expires_at: expires_in
                .map(|e| -> anyhow::Result<u64> {
                    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() + e.as_secs())
                })
                .transpose()?,
        })
    }

    /// Updates the credentials with updated information.
    pub fn update(&mut self, tokens: Tokens) {
        self.access_token = tokens.access_token;
        self.refresh_token = tokens.refresh_token.or(self.refresh_token.take());
        self.expires_at = tokens.expires_at;
    }

    /// Loads the saved credentials from the given path.
    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Tokens> {
        let tokens = std::fs::read_to_string(path).context("Failed to read saved credentials")?;
        let tokens: Tokens = serde_json::from_str(&tokens)?;

        Ok(tokens)
    }

    /// Writes the credentials to the given path.
    pub fn save(&self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        let _ = fs::create_dir_all(
            path.as_ref()
                .parent()
                .context("Failed to create credential store directories")?,
        );

        let json = serde_json::to_string_pretty(self)?;

        Ok(std::fs::write(path, json)?)
    }
}

pub struct CredentialsManager {
    google_config: GoogleConfig,
    credentials_path: PathBuf,
}

impl CredentialsManager {
    pub fn new(google_config: GoogleConfig, credentials_path: impl AsRef<Path>) -> Self {
        CredentialsManager {
            google_config: google_config,
            credentials_path: credentials_path.as_ref().to_path_buf(),
        }
    }

    pub fn authorize(&self) -> anyhow::Result<()> {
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
        let redirect_url = RedirectUrl::new(http_url.to_owned())?;

        let client = self.create_oauth_client(Some(redirect_url))?;

        let (pkce_challange, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

        let (auth_url, crsf_token) = client
            .authorize_url(CsrfToken::new_random)
            .add_scope(Scope::new(GOOGLE_TASKS_AUTH_SCOPE.to_string()))
            .set_pkce_challenge(pkce_challange)
            .url();

        println!(
            "{} {} {}\n{}",
            "Authorize".white(),
            "gotaji".bold().green(),
            "with your Google account to continue...".white(),
            auth_url.to_string().dimmed()
        );

        _ = open::that(auth_url.to_string()).ok();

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

        let (Some(code), Some(state)) = (code, state) else {
            todo!("missing, not good")
        };

        if state != crsf_token.secret() {
            todo!("not good")
        }

        let http = self.create_redirect_client()?;

        let response = client
            .exchange_code(AuthorizationCode::new(code.to_owned()))
            .set_pkce_verifier(pkce_verifier)
            .request(&http)?;

        let tokens = Tokens::new(
            response.access_token(),
            response.refresh_token(),
            response.expires_in(),
        )?;

        tokens.save(self.credentials_path.as_path())?;

        Ok(())
    }

    pub fn get_access_token(&self) -> anyhow::Result<String> {
        if !self.is_token_valid()? {
            debug!("Access token is invalid, trying to refresh...");
            self.refresh_tokens()?;
        }

        let tokens = Tokens::load(self.credentials_path.as_path())?;

        Ok(tokens.access_token)
    }

    pub fn is_token_valid(&self) -> anyhow::Result<bool> {
        let tokens = Tokens::load(self.credentials_path.as_path())?;
        let http = reqwest::blocking::Client::new();

        // TODO: Not sure about these checks, gotta think this through
        // if let Some(exp_time) = tokens.expires_at
        //     && exp_time > SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs()
        // {
        //     debug!("Token's expiration time not passed yet");

        //     println!(
        //         "Saved token is {} {}",
        //         "GOOD".bold().green(),
        //         "(probably, not expired)".dimmed()
        //     );

        //     return Ok(true);
        // }

        #[derive(Serialize)]
        struct TokenInfoBody {
            access_token: String,
        }

        let response = http
            .get("https://oauth2.googleapis.com/tokeninfo")
            .query(&TokenInfoBody {
                access_token: tokens.access_token,
            })
            .send()?;

        let is_success = response.status().is_success();

        if is_success {
            println!(
                "Saved token is {} {}",
                "GOOD".bold().green(),
                "(probably)".dimmed()
            );
        } else {
            println!(
                "Saved token is {} {}",
                "BAD".bold().red(),
                "(refresh?)".dimmed()
            )
        }

        Ok(is_success)
    }

    fn refresh_tokens(&self) -> anyhow::Result<()> {
        let mut tokens = Tokens::load(self.credentials_path.as_path())?;

        let refresh_token = RefreshToken::new(
            tokens
                .refresh_token
                .clone()
                .context("Missing refresh token")?,
        );
        let http = self.create_redirect_client()?;

        let client = self.create_oauth_client(None)?;
        let response = client
            .exchange_refresh_token(&refresh_token)
            .request(&http)?;

        let refreshed = Tokens::new(
            response.access_token(),
            response.refresh_token(),
            response.expires_in(),
        )?;

        tokens.update(refreshed);
        tokens.save(self.credentials_path.as_path())?;

        Ok(())
    }

    /// Creates a new OAuth client for Google.
    fn create_oauth_client(
        &self,
        redirect_url: Option<RedirectUrl>,
    ) -> anyhow::Result<GoogleOAuthClient> {
        const AUTH_URI: &str = "https://accounts.google.com/o/oauth2/auth";
        const TOKEN_URI: &str = "https://oauth2.googleapis.com/token";
        const REOVKE_URL: &str = "https://oauth2.googleapis.com/revoke";

        let mut client = BasicClient::new(ClientId::new(self.google_config.client_id.to_string()))
            .set_client_secret(ClientSecret::new(
                self.google_config.client_secret.to_string(),
            ))
            .set_auth_uri(AuthUrl::new(AUTH_URI.to_string())?)
            .set_token_uri(TokenUrl::new(TOKEN_URI.to_string())?)
            .set_revocation_url(RevocationUrl::new(REOVKE_URL.to_string())?);

        if let Some(redirect_url) = redirect_url {
            client = client.set_redirect_uri(redirect_url);
        }

        Ok(client)
    }

    /// Creates a new OAuth HTTP client with redirect policy of none.
    fn create_redirect_client(&self) -> anyhow::Result<oauth2::reqwest::blocking::Client> {
        let http = oauth2::reqwest::blocking::Client::builder()
            .redirect(oauth2::reqwest::redirect::Policy::none())
            .build()?;

        Ok(http)
    }
}
