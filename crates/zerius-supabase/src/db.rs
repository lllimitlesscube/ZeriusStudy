use serde_json::json;
use uuid::Uuid;

use zerius_core::{
    datetime_local_to_rfc3339, validate_session_input, validate_share_link_draft,
    validate_subject_draft, validate_task_draft, ClassSession, ShareLink, ShareLinkDraft, Subject,
    SubjectDraft, TaskDraft, TaskFile, TaskItem, TaskStatus,
};

use crate::{ApiError, SupabaseClient};

impl SupabaseClient {
    pub async fn fetch_subjects(&self, access_token: &str) -> Result<Vec<Subject>, ApiError> {
        self.ensure_configured()?;
        let resp = self
            .http()
            .get(self.endpoint("/rest/v1/subjects?select=*&order=subject_code.asc,section.asc"))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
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

    pub async fn fetch_class_sessions(
        &self,
        access_token: &str,
    ) -> Result<Vec<ClassSession>, ApiError> {
        self.ensure_configured()?;
        let resp = self
            .http()
            .get(self.endpoint(
                "/rest/v1/class_sessions?select=*&order=day_of_week.asc,start_time.asc",
            ))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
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

    pub async fn create_subject_with_sessions(
        &self,
        access_token: &str,
        draft: &SubjectDraft,
    ) -> Result<(Subject, Vec<ClassSession>), ApiError> {
        self.ensure_configured()?;
        validate_subject_draft(draft).map_err(|e| ApiError::InvalidInput(e.to_string()))?;

        let resp = self
            .http()
            .post(self.endpoint("/rest/v1/subjects"))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .header("Prefer", "return=representation")
            .json(&json!({
                "subject_code": draft.subject_code.trim(),
                "subject_name": draft.subject_name.trim(),
                "section": draft.section.trim(),
                "term": draft.term.trim(),
                "color_hex": draft.color_hex.trim().to_uppercase(),
                "notes": draft.notes,
            }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        let created_list: Vec<Subject> = resp
            .json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))?;
        let subject = created_list
            .into_iter()
            .next()
            .ok_or_else(|| ApiError::Serialization("Created subject missing in response.".into()))?;

        match self
            .insert_sessions_for_subject(access_token, subject.id, draft)
            .await
        {
            Ok(sessions) => Ok((subject, sessions)),
            Err(err) => {
                // Roll back the subject row so no slotless subject is left behind.
                let _ = self.delete_subject(access_token, subject.id).await;
                Err(err)
            }
        }
    }

    pub async fn update_subject_with_sessions(
        &self,
        access_token: &str,
        subject_id: Uuid,
        draft: &SubjectDraft,
    ) -> Result<(Subject, Vec<ClassSession>), ApiError> {
        self.ensure_configured()?;
        validate_subject_draft(draft).map_err(|e| ApiError::InvalidInput(e.to_string()))?;

        let resp = self
            .http()
            .patch(self.endpoint(&format!("/rest/v1/subjects?id=eq.{subject_id}")))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .header("Prefer", "return=representation")
            .json(&json!({
                "subject_code": draft.subject_code.trim(),
                "subject_name": draft.subject_name.trim(),
                "section": draft.section.trim(),
                "term": draft.term.trim(),
                "color_hex": draft.color_hex.trim().to_uppercase(),
                "notes": draft.notes,
            }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        let updated: Vec<Subject> = resp
            .json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))?;
        let subject = updated
            .into_iter()
            .next()
            .ok_or_else(|| ApiError::Serialization("Updated subject missing in response.".into()))?;

        // Replace sessions for this subject.
        let del_resp = self
            .http()
            .delete(self.endpoint(&format!("/rest/v1/class_sessions?subject_id=eq.{subject_id}")))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !del_resp.status().is_success() {
            return Err(Self::parse_error(del_resp).await);
        }

        let sessions = self
            .insert_sessions_for_subject(access_token, subject_id, draft)
            .await?;
        Ok((subject, sessions))
    }

    async fn insert_sessions_for_subject(
        &self,
        access_token: &str,
        subject_id: Uuid,
        draft: &SubjectDraft,
    ) -> Result<Vec<ClassSession>, ApiError> {
        let mut payload = Vec::with_capacity(draft.sessions.len());
        for slot in &draft.sessions {
            let (day, start, end, room) =
                validate_session_input(slot).map_err(|e| ApiError::InvalidInput(e.to_string()))?;
            payload.push(json!({
                "subject_id": subject_id,
                "day_of_week": day,
                "start_time": start,
                "end_time": end,
                "classroom_number": room,
            }));
        }

        let resp = self
            .http()
            .post(self.endpoint("/rest/v1/class_sessions"))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .header("Prefer", "return=representation")
            .json(&payload)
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

    pub async fn delete_subject(&self, access_token: &str, subject_id: Uuid) -> Result<(), ApiError> {
        self.ensure_configured()?;
        let resp = self
            .http()
            .delete(self.endpoint(&format!("/rest/v1/subjects?id=eq.{subject_id}")))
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

    pub async fn fetch_tasks(
        &self,
        access_token: &str,
        subject_id: Option<Uuid>,
    ) -> Result<Vec<TaskItem>, ApiError> {
        self.ensure_configured()?;
        let path = match subject_id {
            Some(id) => format!(
                "/rest/v1/tasks?subject_id=eq.{id}&select=*&order=due_at.asc.nullslast,created_at.desc"
            ),
            None => "/rest/v1/tasks?select=*&order=due_at.asc.nullslast,created_at.desc".to_string(),
        };
        let resp = self
            .http()
            .get(self.endpoint(&path))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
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

    pub async fn create_task(
        &self,
        access_token: &str,
        subject_id: Uuid,
        draft: &TaskDraft,
    ) -> Result<TaskItem, ApiError> {
        self.ensure_configured()?;
        validate_task_draft(draft).map_err(|e| ApiError::InvalidInput(e.to_string()))?;
        let due_at = draft
            .due_at
            .as_deref()
            .and_then(datetime_local_to_rfc3339);

        let resp = self
            .http()
            .post(self.endpoint("/rest/v1/tasks"))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .header("Prefer", "return=representation")
            .json(&json!({
                "subject_id": subject_id,
                "title": draft.title.trim(),
                "description": draft.description.trim(),
                "due_at": due_at,
                "status": draft.status.as_str(),
            }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        let rows: Vec<TaskItem> = resp
            .json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))?;
        rows.into_iter()
            .next()
            .ok_or_else(|| ApiError::Serialization("Created task missing in response.".into()))
    }

    pub async fn update_task(
        &self,
        access_token: &str,
        task_id: Uuid,
        draft: &TaskDraft,
    ) -> Result<TaskItem, ApiError> {
        self.ensure_configured()?;
        validate_task_draft(draft).map_err(|e| ApiError::InvalidInput(e.to_string()))?;
        let due_at = draft
            .due_at
            .as_deref()
            .and_then(datetime_local_to_rfc3339);

        let resp = self
            .http()
            .patch(self.endpoint(&format!("/rest/v1/tasks?id=eq.{task_id}")))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .header("Prefer", "return=representation")
            .json(&json!({
                "title": draft.title.trim(),
                "description": draft.description.trim(),
                "due_at": due_at,
                "status": draft.status.as_str(),
            }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        let rows: Vec<TaskItem> = resp
            .json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))?;
        rows.into_iter()
            .next()
            .ok_or_else(|| ApiError::Serialization("Updated task missing in response.".into()))
    }

    pub async fn update_task_status(
        &self,
        access_token: &str,
        task_id: Uuid,
        status: TaskStatus,
    ) -> Result<(), ApiError> {
        self.ensure_configured()?;
        let resp = self
            .http()
            .patch(self.endpoint(&format!("/rest/v1/tasks?id=eq.{task_id}")))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .json(&json!({ "status": status.as_str() }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        Ok(())
    }

    pub async fn delete_task(&self, access_token: &str, task_id: Uuid) -> Result<(), ApiError> {
        self.ensure_configured()?;
        let resp = self
            .http()
            .delete(self.endpoint(&format!("/rest/v1/tasks?id=eq.{task_id}")))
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

    pub async fn fetch_task_files(
        &self,
        access_token: &str,
        subject_id: Option<Uuid>,
    ) -> Result<Vec<TaskFile>, ApiError> {
        self.ensure_configured()?;
        let path = match subject_id {
            Some(id) => format!("/rest/v1/task_files?subject_id=eq.{id}&select=*&order=created_at.desc"),
            None => "/rest/v1/task_files?select=*&order=created_at.desc".to_string(),
        };
        let resp = self
            .http()
            .get(self.endpoint(&path))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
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

    pub async fn insert_task_file_record(
        &self,
        access_token: &str,
        subject_id: Uuid,
        task_id: Option<Uuid>,
        storage_path: &str,
        file_name: &str,
        mime_type: &str,
        size_bytes: u64,
    ) -> Result<TaskFile, ApiError> {
        self.ensure_configured()?;
        let resp = self
            .http()
            .post(self.endpoint("/rest/v1/task_files"))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .header("Prefer", "return=representation")
            .json(&json!({
                "subject_id": subject_id,
                "task_id": task_id,
                "storage_path": storage_path,
                "file_name": file_name,
                "mime_type": mime_type,
                "size_bytes": size_bytes,
            }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        let rows: Vec<TaskFile> = resp
            .json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))?;
        rows.into_iter()
            .next()
            .ok_or_else(|| ApiError::Serialization("Created file record missing in response.".into()))
    }

    pub async fn delete_task_file_record(
        &self,
        access_token: &str,
        file_id: Uuid,
    ) -> Result<(), ApiError> {
        self.ensure_configured()?;
        let resp = self
            .http()
            .delete(self.endpoint(&format!("/rest/v1/task_files?id=eq.{file_id}")))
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

    pub async fn fetch_share_links(&self, access_token: &str) -> Result<Vec<ShareLink>, ApiError> {
        self.ensure_configured()?;
        let resp = self
            .http()
            .get(self.endpoint("/rest/v1/share_links?select=*&order=created_at.desc"))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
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

    pub async fn create_share_link(
        &self,
        access_token: &str,
        draft: &ShareLinkDraft,
    ) -> Result<ShareLink, ApiError> {
        self.ensure_configured()?;
        validate_share_link_draft(draft).map_err(|e| ApiError::InvalidInput(e.to_string()))?;
        let expires_at = draft
            .expires_at
            .as_deref()
            .and_then(datetime_local_to_rfc3339);

        let resp = self
            .http()
            .post(self.endpoint("/rest/v1/share_links"))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .header("Prefer", "return=representation")
            .json(&json!({
                "label": draft.label.trim(),
                "include_timetable": draft.include_timetable,
                "include_tasks": draft.include_tasks,
                "include_files": draft.include_files,
                "expires_at": expires_at,
            }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        let rows: Vec<ShareLink> = resp
            .json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))?;
        rows.into_iter()
            .next()
            .ok_or_else(|| ApiError::Serialization("Created share link missing in response.".into()))
    }

    pub async fn revoke_share_link(
        &self,
        access_token: &str,
        link_id: Uuid,
    ) -> Result<ShareLink, ApiError> {
        self.ensure_configured()?;
        let now = chrono::Utc::now().to_rfc3339();
        let resp = self
            .http()
            .patch(self.endpoint(&format!("/rest/v1/share_links?id=eq.{link_id}")))
            .header("apikey", self.anon_key())
            .bearer_auth(access_token)
            .header("Prefer", "return=representation")
            .json(&json!({
                "is_active": false,
                "revoked_at": now,
            }))
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(Self::parse_error(resp).await);
        }
        let rows: Vec<ShareLink> = resp
            .json()
            .await
            .map_err(|e| ApiError::Serialization(e.to_string()))?;
        rows.into_iter()
            .next()
            .ok_or_else(|| ApiError::Serialization("Revoked share link missing in response.".into()))
    }

    pub async fn delete_share_link(&self, access_token: &str, link_id: Uuid) -> Result<(), ApiError> {
        self.ensure_configured()?;
        let resp = self
            .http()
            .delete(self.endpoint(&format!("/rest/v1/share_links?id=eq.{link_id}")))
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
}
