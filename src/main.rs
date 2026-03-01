use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use minimax_tts_proxy::{
    config::Config,
    handlers::{health, speech, voices},
    providers::{minimax::MiniMaxProvider, TtsProvider},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "minimax_tts_proxy=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env()?;
    tracing::info!("Loaded configuration for MiniMax TTS Proxy");

    let provider: Arc<dyn TtsProvider> = Arc::new(MiniMaxProvider::new(config.clone()));

    let app = Router::new()
        .route("/health", get(health::health_handler))
        .route("/v1/voices", get(voices::voices_handler))
        .route("/v1/audio/speech", post(speech::speech_handler))
        .with_state(provider);

    let addr = format!("{}:{}", config.host, config.port);
    let listener = TcpListener::bind(&addr).await?;

    tracing::info!("🦀 MiniMax TTS Proxy listening on {}", addr);
    tracing::info!("📡 OpenAI endpoint: http://{}/v1/audio/speech", addr);

    axum::serve(listener, app).await?;

    Ok(())
}
