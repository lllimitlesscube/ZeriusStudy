use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupabaseConfig {
    pub url: String,
    pub anon_key: String,
    pub share_base_url: String,
}

impl SupabaseConfig {
    /// Reads compile-time env vars (safe for Windows, Android APK, and Web WASM bundles).
    pub fn from_compile_env() -> Self {
        let url = option_env!("SUPABASE_URL").unwrap_or("").trim().trim_end_matches('/').to_string();
        let anon_key = option_env!("SUPABASE_ANON_KEY").unwrap_or("").trim().to_string();
        let share_base_url = option_env!("SHARE_BASE_URL")
            .unwrap_or("http://127.0.0.1:8080")
            .trim()
            .trim_end_matches('/')
            .to_string();
        Self {
            url,
            anon_key,
            share_base_url,
        }
    }

    pub fn with_runtime_share_base(mut self, origin: Option<String>) -> Self {
        if let Some(o) = origin {
            let trimmed = o.trim().trim_end_matches('/');
            if !trimmed.is_empty() && (trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
                if self.share_base_url.is_empty() || self.share_base_url == "http://127.0.0.1:8080" {
                    self.share_base_url = trimmed.to_string();
                }
            }
        }
        self
    }

    pub fn is_configured(&self) -> bool {
        !self.url.is_empty()
            && !self.anon_key.is_empty()
            && !self.url.contains("YOUR_PROJECT_REF")
            && !self.anon_key.contains("YOUR_SUPABASE_")
            && (self.url.starts_with("https://") || self.url.starts_with("http://"))
    }
}
