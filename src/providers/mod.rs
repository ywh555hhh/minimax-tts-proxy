pub mod minimax;

use async_trait::async_trait;
use bytes::Bytes;
use crate::error::Result;

#[async_trait]
pub trait TtsProvider: Send + Sync {
    async fn synthesize(&self, text: &str, voice_id: &str, speed: f32) -> Result<Bytes>;
}
