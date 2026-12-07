use crate::config::GoogleConfig;

#[derive(serde::Serialize, serde::Deserialize)]
struct Tokens {
    acceess_token: String,
    refresh_token: String,
    expires_at: u64,
}

impl Tokens {
    pub fn load() {
        todo!()
    }

    pub fn save() {
        todo!()
    }
}

pub fn authorize(config: &GoogleConfig) -> anyhow::Result<()> {
    todo!()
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
