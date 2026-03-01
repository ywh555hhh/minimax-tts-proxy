use axum::Json;
use serde_json::json;
use crate::voice;

pub async fn voices_handler() -> Json<serde_json::Value> {
    Json(json!({
        "voices": voice::get_all_voices()
    }))
}
