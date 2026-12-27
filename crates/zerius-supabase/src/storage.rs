use serde::Deserialize;
use serde_json::json;

use zerius_core::SignedDownloadUrl;

use crate::{ApiError, SupabaseClient};

pub const STORAGE_BUCKET: &str = "study-files";

#[derive(Debug, Deserialize)]
struct SignResponse {
    #[serde(rename = "signedURL")]
    signed_url: String,
}

fn encode_storage_path(path: &str) -> String {
    path.split('/')
        .map(|seg| urlencoding::encode(seg).into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

impl SupabaseClient {
    pub async fn upload_file_bytes(
        &self,
        access_token: &str,
        storage_path: &str,
        mime_type: &str,
        bytes: Vec<u8>,
    ) -> Result<(), ApiError> {
        self.ensure_configured()?;
        let encoded = encode_storage_path(storage_path);
        let resp = self
            .http()
            .post(self.endpoint(&format!("/storage/v1/object/{STORAGE_BUCKET}/{encoded}")))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .header("Content-Type", mime_type)
            .header("x-upsert", "false")
            .body(bytes)
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        Ok(())
    }

    pub async fn create_owner_signed_url(
        &self,
        access_token: &str,
        storage_path: &str,
        file_name: &str,
        mime_type: &str,
        expires_in_secs: u64,
    ) -> Result<SignedDownloadUrl, ApiError> {
        self.ensure_configured()?;
        let encoded = encode_storage_path(storage_path);
        let resp = self
            .http()
            .post(self.endpoint(&format!("/storage/v1/object/sign/{STORAGE_BUCKET}/{encoded}")))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .json(&json!({ "expiresIn": expires_in_secs }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        let body: SignResponse = resp
            .json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))?;

        let raw = if body.signed_url.starts_with("http://") || body.signed_url.starts_with("https://") {
            body.signed_url
        } else {
            self.endpoint(&format!("/storage/v1{}", body.signed_url))
        };
        let sep = if raw.contains('?') { '&' } else { '?' };
        let safe_dl = urlencoding::encode(file_name);
        Ok(SignedDownloadUrl {
            url: format!("{raw}{sep}download={safe_dl}"),
            file_name: file_name.to_string(),
            mime_type: mime_type.to_string(),
        })
    }

    pub async fn delete_storage_object(
        &self,
        access_token: &str,
        storage_path: &str,
    ) -> Result<(), ApiError> {
        self.ensure_configured()?;
        let resp = self
            .http()
            .delete(self.endpoint(&format!("/storage/v1/object/{STORAGE_BUCKET}")))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .json(&json!({ "prefixes": [storage_path] }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        Ok(())
    }
}
