use serde_json::json;
use uuid::Uuid;

use zerius_core::{SharedStudySpace, SignedDownloadUrl};

use crate::{ApiError, SupabaseClient};

impl SupabaseClient {
    /// Fetches a read-only shared study space using an unauthenticated anon request.
    /// Returns `Ok(None)` when the token is invalid, expired, or revoked.
    pub async fn fetch_shared_study_space(
        &self,
        token: &str,
    ) -> Result<Option<SharedStudySpace>, ApiError> {
        self.ensure_configured()?;
        let clean = token.trim();
        if clean.len() < 32 || clean.len() > 128 {
            return Ok(None);
        }

        let resp = self
            .http()
            .post(self.endpoint("/rest/v1/rpc/get_shared_study_space"))
            .header("apikey", self.anon_key())
            .json(&json!({ "p_token": clean }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        resp.json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))
    }

    /// Requests a 5-minute signed download URL from the `shared-file-url` Edge Function.
    pub async fn fetch_shared_file_download_url(
        &self,
        token: &str,
        file_id: Uuid,
    ) -> Result<SignedDownloadUrl, ApiError> {
        self.ensure_configured()?;
        let resp = self
            .http()
            .post(self.endpoint("/functions/v1/shared-file-url"))
            .header("apikey", self.anon_key())
            .json(&json!({
                "token": token.trim(),
                "file_id": file_id.to_string(),
            }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        resp.json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))
    }
}
