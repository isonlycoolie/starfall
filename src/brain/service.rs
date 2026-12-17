//! Services people have keys for. All of them speak the same language, so each is only an address.
pub struct Service {
    pub name: &'static str,
    pub address: &'static str,
    /// Where one gets a key. Empty when none is needed.
    pub keys: &'static str,
    /// What to begin with, best first: parts of a model's name.
    begin: &'static [&'static str],
}

const fn service(
    name: &'static str,
    address: &'static str,
    keys: &'static str,
    begin: &'static [&'static str],
) -> Service {
    Service { name, address, keys, begin }
}

/// In the order of the list in settings. What is not here is "Custom".
pub const SERVICES: [Service; 10] = [
    service("OpenAI", "https://api.openai.com/v1", "https://platform.openai.com/api-keys", &["luna", "gpt-"]),
    service("Anthropic", "https://api.anthropic.com/v1", "https://platform.claude.com/settings/keys", &["sonnet"]),
    service(
        "Google Gemini",
        "https://generativelanguage.googleapis.com/v1beta/openai",
        "https://aistudio.google.com/apikey",
        &["flash"],
    ),
    service("OpenRouter", "https://openrouter.ai/api/v1", "https://openrouter.ai/keys", &["claude-sonnet", "flash"]),
    service("Groq", "https://api.groq.com/openai/v1", "https://console.groq.com/keys", &["gpt-oss", "llama"]),
    service("DeepSeek", "https://api.deepseek.com/v1", "https://platform.deepseek.com/api_keys", &["flash", "chat"]),
    service("Mistral", "https://api.mistral.ai/v1", "https://console.mistral.ai/api-keys", &["medium", "large"]),
    service("xAI", "https://api.x.ai/v1", "https://console.x.ai", &["fast", "grok"]),
    service("Ollama", "http://localhost:11434/v1", "", &[]),
    service("LM Studio", "http://localhost:1234/v1", "", &[]),
];

pub fn service_at(address: &str) -> Option<usize> {
    SERVICES.iter().position(|s| s.address == address)
}

/// The model to begin with, out of those the service has.
pub fn first_choice<'a>(address: &str, models: &'a [String]) -> Option<&'a String> {
    let wanted = service_at(address).map_or(&[][..], |i| SERVICES[i].begin);
    wanted.iter().find_map(|w| models.iter().find(|m| m.contains(w) && !m.contains(':'))).or(models.first())
}

/// Many services list everything they have. These cannot hold a conversation.
pub fn can_talk(model: &str) -> bool {
    const OTHERS: [&str; 16] = [
        "embed",
        "whisper",
        "tts",
        "audio",
        "image",
        "moderation",
        "dall-e",
        "sora",
        "realtime",
        "transcribe",
        "guard",
        "rerank",
        "veo",
        "lyria",
        "ocr",
        "banana",
    ];
    !OTHERS.iter().any(|o| model.contains(o))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_begins_with_a_model_that_suits() {
        let models = ["x/other", "a/claude-sonnet-9:batch", "a/claude-sonnet-9"].map(String::from);
        assert_eq!(first_choice("https://openrouter.ai/api/v1", &models).unwrap(), "a/claude-sonnet-9");
        assert_eq!(first_choice("http://somewhere/v1", &models).unwrap(), "x/other");
    }
    #[test]
    fn only_models_that_talk_are_offered() {
        assert!(can_talk("gpt-6-luna") && !can_talk("text-embedding-3-small"));
    }
}
