use async_trait::async_trait;
use bytes::Bytes;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use crate::{
    config::Config,
    error::{ProxyError, Result},
};
use super::TtsProvider;

#[derive(Serialize)]
struct MiniMaxRequest {
    text: String,
    model: String,
    voice_setting: VoiceSetting,
    audio_setting: AudioSetting,
}

#[derive(Serialize)]
struct VoiceSetting {
    voice_id: String,
    speed: f32,
}

#[derive(Serialize)]
struct AudioSetting {
    sample_rate: u32,
    bitrate: u32,
    format: String,
}

#[derive(Deserialize)]
struct MiniMaxResponse {
    data: AudioData,
}

#[derive(Deserialize)]
struct AudioData {
    audio: String,  // Hex-encoded audio data
}

pub struct MiniMaxProvider {
    client: Client,
    config: Config,
}

impl MiniMaxProvider {
    pub fn new(config: Config) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .expect("Failed to create HTTP client");

        Self { client, config }
    }
}

#[async_trait]
impl TtsProvider for MiniMaxProvider {
    async fn synthesize(&self, text: &str, voice_id: &str, speed: f32) -> Result<Bytes> {
        let minimax_speed = ((speed - 0.25) / (4.0 - 0.25) * (2.0 - 0.5) + 0.5).clamp(0.5, 2.0);

        let request = MiniMaxRequest {
            text: text.to_string(),
            model: "speech-02-turbo".to_string(),
            voice_setting: VoiceSetting {
                voice_id: voice_id.to_string(),
                speed: minimax_speed,
            },
            audio_setting: AudioSetting {
                sample_rate: 32000,
                bitrate: 128000,
                format: "mp3".to_string(),
            },
        };

        let url = format!("{}?GroupId={}", self.config.api_endpoint, self.config.group_id);

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .json(&request)
            .send()
            .await
            .map_err(ProxyError::HttpRequest)?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(ProxyError::UpstreamError(error_text));
        }

        let minimax_response: MiniMaxResponse = response
            .json()
            .await
            .map_err(ProxyError::HttpRequest)?;

        let audio_bytes = hex::decode(&minimax_response.data.audio)
            .map_err(|e| ProxyError::UpstreamError(format!("Failed to decode hex audio: {}", e)))?;

        Ok(Bytes::from(audio_bytes))
    }
}
