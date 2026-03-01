use anyhow::Result;
use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub api_key: String,
    pub group_id: String,
    pub api_endpoint: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Config {
            host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(3900),
            api_key: env::var("MINIMAX_API_KEY")
                .map_err(|_| anyhow::anyhow!("MINIMAX_API_KEY required"))?,
            group_id: env::var("MINIMAX_GROUP_ID")
                .map_err(|_| anyhow::anyhow!("MINIMAX_GROUP_ID required"))?,
            api_endpoint: env::var("MINIMAX_API_ENDPOINT")
                .unwrap_or_else(|_| "https://api.minimax.chat/v1/t2a_v2".to_string()),
        })
    }
}
