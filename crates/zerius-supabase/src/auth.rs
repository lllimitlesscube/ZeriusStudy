use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use zerius_core::{validate_email, validate_password, Profile};

use crate::{ApiError, SupabaseClient};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthSession {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    pub user: AuthUser,
}

impl AuthSession {
    /// Returns true if the access token has expired or expires within 60 seconds.
    pub fn needs_refresh(&self, now_epoch_secs: i64) -> bool {
        self.expires_at <= now_epoch_secs + 60
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignUpResult {
    pub session: Option<AuthSession>,
    pub confirmation_required: bool,
}

#[derive(Debug, Deserialize)]
struct GoTrueTokenResponse {
    access_token: String,
    refresh_token: String,
    #[serde(default)]
    expires_in: Option<i64>,
    #[serde(default)]
    expires_at: Option<i64>,
    user: GoTrueUser,
}

#[derive(Debug, Deserialize)]
struct GoTrueSignUpResponse {
    #[serde(default)]
    access_token: Option<String>,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    expires_in: Option<i64>,
    #[serde(default)]
    expires_at: Option<i64>,
    #[serde(default)]
    user: Option<GoTrueUser>,
}

#[derive(Debug, Deserialize)]
struct GoTrueUser {
    id: Uuid,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    user_metadata: Option<serde_json::Value>,
}

impl GoTrueUser {
    fn into_auth_user(self) -> AuthUser {
        let email = self.email.unwrap_or_default();
        let meta_name = self
            .user_metadata
            .as_ref()
            .and_then(|v| v.get("display_name"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let fallback = email
            .split('@')
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or("Student")
            .to_string();
        AuthUser {
            id: self.id,
            email,
            display_name: meta_name.unwrap_or(fallback),
        }
    }
}

fn now_epoch_secs() -> i64 {
    chrono::Utc::now().timestamp()
}

fn compute_expires_at(expires_at: Option<i64>, expires_in: Option<i64>) -> i64 {
    expires_at.unwrap_or_else(|| now_epoch_secs() + expires_in.unwrap_or(3600))
}

impl SupabaseClient {
    pub async fn sign_up(
        &self,
        email: &str,
        password: &str,
        display_name: &str,
    ) -> Result<SignUpResult, ApiError> {
        self.ensure_configured()?;
        let email = validate_email(email).map_err(|e| ApiError::InvalidInput(e.to_string()))?;
        validate_password(password).map_err(|e| ApiError::InvalidInput(e.to_string()))?;
        let display_name = display_name.trim();
        if display_name.chars().count() > 100 {
            return Err(ApiError::InvalidInput(
                "Display name must be 100 characters or fewer.".into(),
            ));
        }

        let resp = self
            .http()
            .post(self.endpoint("/auth/v1/signup"))
            .header("apikey", self.anon_key())
            .json(&json!({
                "email": email,
                "password": password,
                "data": { "display_name": display_name }
            }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }

        let parsed: GoTrueSignUpResponse = resp
            .json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))?;

        if let (Some(access_token), Some(refresh_token), Some(user)) =
            (parsed.access_token, parsed.refresh_token, parsed.user)
        {
            Ok(SignUpResult {
                session: Some(AuthSession {
                    access_token,
                    refresh_token,
                    expires_at: compute_expires_at(parsed.expires_at, parsed.expires_in),
                    user: user.into_auth_user(),
                }),
                confirmation_required: false,
            })
        } else {
            Ok(SignUpResult {
                session: None,
                confirmation_required: true,
            })
        }
    }

    pub async fn sign_in(&self, email: &str, password: &str) -> Result<AuthSession, ApiError> {
        self.ensure_configured()?;
        let email = validate_email(email).map_err(|e| ApiError::InvalidInput(e.to_string()))?;
        if password.is_empty() {
            return Err(ApiError::InvalidInput("Password is required.".into()));
        }

        let resp = self
            .http()
            .post(self.endpoint("/auth/v1/token?grant_type=password"))
            .header("apikey", self.anon_key())
            .json(&json!({
                "email": email,
                "password": password
            }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }

        let parsed: GoTrueTokenResponse = resp
            .json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))?;

        Ok(AuthSession {
            access_token: parsed.access_token,
            refresh_token: parsed.refresh_token,
            expires_at: compute_expires_at(parsed.expires_at, parsed.expires_in),
            user: parsed.user.into_auth_user(),
        })
    }

    pub async fn refresh_session(&self, refresh_token: &str) -> Result<AuthSession, ApiError> {
        self.ensure_configured()?;
        let resp = self
            .http()
            .post(self.endpoint("/auth/v1/token?grant_type=refresh_token"))
            .header("apikey", self.anon_key())
            .json(&json!({ "refresh_token": refresh_token }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }

        let parsed: GoTrueTokenResponse = resp
            .json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))?;

        Ok(AuthSession {
            access_token: parsed.access_token,
            refresh_token: parsed.refresh_token,
            expires_at: compute_expires_at(parsed.expires_at, parsed.expires_in),
            user: parsed.user.into_auth_user(),
        })
    }

    pub async fn sign_out(&self, access_token: &str) -> Result<(), ApiError> {
        if !self.is_configured() {
            return Ok(());
        }
        let resp = self
            .http()
            .post(self.endpoint("/auth/v1/logout"))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        Ok(())
    }

    pub async fn fetch_profile(
        &self,
        access_token: &str,
        user_id: Uuid,
    ) -> Result<Option<Profile>, ApiError> {
        self.ensure_configured()?;
        let resp = self
            .http()
            .get(self.endpoint(&format!("/rest/v1/profiles?id=eq.{user_id}&select=*")))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        let rows: Vec<Profile> = resp
            .json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))?;
        Ok(rows.into_iter().next())
    }

    pub async fn update_profile_name(
        &self,
        access_token: &str,
        user_id: Uuid,
        display_name: &str,
    ) -> Result<(), ApiError> {
        self.ensure_configured()?;
        let cleaned = display_name.trim();
        if cleaned.chars().count() > 100 {
            return Err(ApiError::InvalidInput(
                "Display name must be 100 characters or fewer.".into(),
            ));
        }
        let resp = self
            .http()
            .patch(self.endpoint(&format!("/rest/v1/profiles?id=eq.{user_id}")))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .json(&json!({ "display_name": cleaned }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        Ok(())
    }
}
