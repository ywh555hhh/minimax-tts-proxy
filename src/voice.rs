use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Voice {
    pub id: String,
    pub name: String,
}

// Voice mapping: OpenAI voice name -> MiniMax voice_id
pub fn voice_name_to_id(voice_name: &str) -> Option<String> {
    let lower = voice_name.to_lowercase();
    match lower.as_str() {
        // Custom voices
        "mature" => Some("Chinese (Mandarin)_Mature_Woman".to_string()),
        "diadia" => Some("diadia_xuemei".to_string()),
        "qiaopi" => Some("presenter_female".to_string()),
        "xuemei" => Some("diadia_xuemei".to_string()),
        "xiaomei" => Some("presenter_female".to_string()),
        "presenter_female" => Some("presenter_female".to_string()),
        "narrator" => Some("Chinese (Mandarin)_Narrator".to_string()),
        
        // OpenAI-compatible voices
        "alloy" => Some("Chinese (Mandarin)_Mature_Woman".to_string()),
        "echo" => Some("Chinese (Mandarin)_Young_Man".to_string()),
        "fable" => Some("Chinese (Mandarin)_Narrator".to_string()),
        "onyx" => Some("Chinese (Mandarin)_Middle_Aged_Man".to_string()),
        "nova" => Some("Chinese (Mandarin)_Young_Man".to_string()),
        "shimmer" => Some("Chinese (Mandarin)_Lovely_Girl".to_string()),
        
        // Pass through unknown voice names (might be MiniMax voice IDs)
        other => Some(other.to_string()),
    }
}

pub fn get_all_voices() -> Vec<Voice> {
    vec![
        Voice { id: "mature".to_string(), name: "Mature Woman (Chinese)".to_string() },
        Voice { id: "diadia".to_string(), name: "Diadia Xuemei".to_string() },
        Voice { id: "qiaopi".to_string(), name: "Qiaopi (Presenter Female)".to_string() },
        Voice { id: "alloy".to_string(), name: "Alloy (OpenAI compatible)".to_string() },
        Voice { id: "echo".to_string(), name: "Echo (OpenAI compatible)".to_string() },
        Voice { id: "fable".to_string(), name: "Fable (OpenAI compatible)".to_string() },
        Voice { id: "onyx".to_string(), name: "Onyx (OpenAI compatible)".to_string() },
        Voice { id: "nova".to_string(), name: "Nova (OpenAI compatible)".to_string() },
        Voice { id: "shimmer".to_string(), name: "Shimmer (OpenAI compatible)".to_string() },
    ]
}
