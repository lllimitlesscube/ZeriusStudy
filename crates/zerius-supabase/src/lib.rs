pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod share;
pub mod storage;

pub use auth::{AuthSession, AuthUser, SignUpResult};
pub use config::SupabaseConfig;
pub use error::ApiError;

use reqwest::Client;

#[derive(Clone, Debug)]
pub struct SupabaseClient {
    config: SupabaseConfig,
    http: Client,
}

impl SupabaseClient {
    pub fn new(config: SupabaseConfig) -> Result<Self, ApiError> {
        let http = Client::builder()
            .build()
            .map_err(|e| ApiError::Network(e.to_string()))?;
        Ok(Self { config, http })
    }

    pub fn config(&self) -> &SupabaseConfig {
        &self.config
    }

    pub fn is_configured(&self) -> bool {
        self.config.is_configured()
    }

    pub fn share_url_for_token(&self, token: &str) -> String {
        let base = self.config.share_base_url.trim_end_matches('/');
        format!("{base}/s/{token}")
    }

    pub(crate) fn http(&self) -> &Client {
        &self.http
    }

    pub(crate) fn ensure_configured(&self) -> Result<(), ApiError> {
        if self.config.is_configured() {
            Ok(())
        } else {
            Err(ApiError::NotConfigured)
        }
    }

    pub(crate) fn endpoint(&self, path: &str) -> String {
        let base = self.config.url.trim_end_matches('/');
        let rel = path.trim_start_matches('/');
        format!("{base}/{rel}")
    }

    pub(crate) fn anon_key(&self) -> &str {
        self.config.anon_key.trim()
    }

    pub(crate) async fn parse_error(resp: reqwest::Response) -> ApiError {
        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap_or_default();
        let message = error::extract_supabase_message(&text)
            .unwrap_or_else(|| if text.trim().is_empty() { format!("Request failed (HTTP {status}).") } else { text });
        if status == 401 {
            ApiError::Unauthorized(message)
        } else {
            ApiError::Http { status, message }
        }
    }
}
