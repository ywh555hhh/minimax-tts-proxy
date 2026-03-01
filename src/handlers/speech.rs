use axum::{extract::State, response::IntoResponse, Json};
use serde::Deserialize;
use std::sync::Arc;
use crate::{
    error::{ProxyError, Result},
    providers::TtsProvider,
    voice,
};

#[derive(Debug, Deserialize)]
pub struct SpeechRequest {
    pub input: String,
    #[serde(default = "default_model")]
    pub model: String,
    pub voice: String,
    #[serde(default = "default_speed")]
    pub speed: f32,
}

fn default_model() -> String {
    "tts-1".to_string()
}

fn default_speed() -> f32 {
    1.0
}

pub async fn speech_handler(
    State(provider): State<Arc<dyn TtsProvider>>,
    Json(request): Json<SpeechRequest>,
) -> Result<impl IntoResponse> {
    let voice_id = voice::voice_name_to_id(&request.voice)
        .ok_or_else(|| ProxyError::InvalidVoice(request.voice.clone()))?;

    let audio_bytes = provider
        .synthesize(&request.input, &voice_id, request.speed)
        .await?;

    Ok((
        [("content-type", "audio/mpeg")],
        audio_bytes,
    ))
}
