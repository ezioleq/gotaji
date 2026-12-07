use std::{collections::HashMap, time::Duration};

mod auth;
mod config;
mod tasks;

use anyhow::Ok;
use oauth2::{
    AuthUrl, ClientId, ClientSecret, CsrfToken, PkceCodeChallenge, RedirectUrl, Scope, TokenUrl,
    basic::BasicClient,
};
use tiny_http::Response;

use crate::config::Config;

const GOOGLE_TASKS_AUTH_SCOPE: &str = "https://www.googleapis.com/auth/tasks";

const AUTH_URI: &str = "https://accounts.google.com/o/oauth2/auth";
const TOKEN_URI: &str = "https://oauth2.googleapis.com/token";

fn main() -> anyhow::Result<()> {
    // auth, status, run, dry-run

    let config = Config::load("config.toml")?;

    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let port = server.server_addr().to_ip().unwrap().port();

    let redirect_url = RedirectUrl::new(format!("http://localhost:{port}")).unwrap();

    let client = BasicClient::new(ClientId::new(config.google.client_id.to_string()))
        .set_client_secret(ClientSecret::new(config.google.client_secret.to_string()))
        .set_auth_uri(AuthUrl::new(AUTH_URI.to_string()).unwrap())
        .set_token_uri(TokenUrl::new(TOKEN_URI.to_string()).unwrap())
        .set_redirect_uri(redirect_url);

    let (pkce_challange, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

    let (auth_url, crsf_token) = client
        .authorize_url(CsrfToken::new_random)
        .add_scope(Scope::new(GOOGLE_TASKS_AUTH_SCOPE.to_string()))
        .set_pkce_challenge(pkce_challange)
        .url();

    println!("Browse to: {}", auth_url);

    let request = server
        .recv_timeout(Duration::from_secs(120))
        .unwrap()
        .expect("Timed out");

    println!("{}", request.url());

    let callback_url =
        url::Url::parse(&format!("http://localhost:{port}{}", request.url())).unwrap();

    request
        .respond(Response::from_string("You can close this tab"))
        .unwrap();

    let params: HashMap<String, String> = callback_url.query_pairs().into_owned().collect();

    let state = params.get("state");
    let code = params.get("code");

    println!("state: {}\ncode: {}", state.unwrap(), code.unwrap());

    Ok(())
}
