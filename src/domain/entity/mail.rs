use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::MailFailureType;
use super::MailState;

use crate::domain::state_machine::{MailHooksState, MailHooksStateMachine, StateMachineError};

/// Strongly-typed ID for `Mail`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MailId(pub Uuid);

impl MailId {
    #[must_use]
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }
    #[must_use]
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }
    #[must_use]
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl std::fmt::Display for MailId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for MailId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for MailId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<MailId> for Uuid {
    fn from(id: MailId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for MailId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for MailId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mail {
    pub id: Uuid,
    pub mail_message_id: Uuid,
    pub(crate) state: MailState,
    pub failure_type: Option<MailFailureType>,
    pub scheduled_date: Option<DateTime<Utc>>,
    pub auto_delete: bool,
    pub failure_reason: Option<String>,
    pub email_to: Option<String>,
    pub email_cc: Option<String>,
    pub reply_to: Option<String>,
    pub headers: serde_json::Value,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl Mail {
    /// Create a builder for `Mail`
    #[must_use]
    pub fn builder() -> MailBuilder {
        <MailBuilder as Default>::default()
    }

    /// Create a new `Mail` with required fields
    #[must_use]
    pub fn new(
        mail_message_id: Uuid,
        state: MailState,
        auto_delete: bool,
        headers: serde_json::Value,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            mail_message_id,
            state,
            failure_type: None,
            scheduled_date: None,
            auto_delete,
            failure_reason: None,
            email_to: None,
            email_cc: None,
            reply_to: None,
            headers,
            metadata: AuditMetadata::default(),
        }
    }

    /// Get the entity's unique identifier
    #[must_use]
    pub fn id(&self) -> &Uuid {
        &self.id
    }

    /// Get a strongly-typed ID for this entity
    #[must_use]
    pub fn typed_id(&self) -> MailId {
        MailId(self.id)
    }

    /// Get when this entity was created
    #[must_use]
    pub fn created_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.created_at.as_ref()
    }

    /// Get when this entity was last updated
    #[must_use]
    pub fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.updated_at.as_ref()
    }

    /// Check if this entity is soft deleted
    #[must_use]
    pub fn is_deleted(&self) -> bool {
        self.metadata.deleted_at.is_some()
    }

    /// Check if this entity is active (not deleted)
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.metadata.deleted_at.is_none()
    }

    /// Get when this entity was deleted
    #[must_use]
    pub fn deleted_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.deleted_at.as_ref()
    }

    /// Get who created this entity
    #[must_use]
    pub fn created_by(&self) -> Option<&Uuid> {
        self.metadata.created_by.as_ref()
    }

    /// Get who last updated this entity
    #[must_use]
    pub fn updated_by(&self) -> Option<&Uuid> {
        self.metadata.updated_by.as_ref()
    }

    /// Get who deleted this entity
    #[must_use]
    pub fn deleted_by(&self) -> Option<&Uuid> {
        self.metadata.deleted_by.as_ref()
    }

    // ==========================================================
    // Fluent Setters (with_* for optional fields)
    // ==========================================================

    /// Set the `failure_type` field (chainable)
    #[must_use]
    pub fn with_failure_type(mut self, value: MailFailureType) -> Self {
        self.failure_type = Some(value);
        self
    }

    /// Set the `scheduled_date` field (chainable)
    #[must_use]
    pub fn with_scheduled_date(mut self, value: DateTime<Utc>) -> Self {
        self.scheduled_date = Some(value);
        self
    }

    /// Set the `failure_reason` field (chainable)
    #[must_use]
    pub fn with_failure_reason(mut self, value: String) -> Self {
        self.failure_reason = Some(value);
        self
    }

    /// Set the `email_to` field (chainable)
    #[must_use]
    pub fn with_email_to(mut self, value: String) -> Self {
        self.email_to = Some(value);
        self
    }

    /// Set the `email_cc` field (chainable)
    #[must_use]
    pub fn with_email_cc(mut self, value: String) -> Self {
        self.email_cc = Some(value);
        self
    }

    /// Set the `reply_to` field (chainable)
    #[must_use]
    pub fn with_reply_to(mut self, value: String) -> Self {
        self.reply_to = Some(value);
        self
    }

    // ==========================================================
    // State Machine
    // ==========================================================

    /// Transition to a new state via the `state` state machine.
    ///
    /// # Errors
    ///
    /// Returns `Err` if the transition is not permitted from the current state.
    /// Use this method instead of assigning `self.state` directly.
    pub fn transition_to(&mut self, new_state: MailHooksState) -> Result<(), StateMachineError> {
        let current = self.state.to_string().parse::<MailHooksState>()?;
        let mut sm = MailHooksStateMachine::from_state(current);
        sm.transition_to_state(new_state)?;
        self.state = new_state
            .to_string()
            .parse::<MailState>()
            .map_err(StateMachineError::InvalidState)?;
        Ok(())
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "mail_message_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.mail_message_id = v;
                    }
                }
                "failure_type" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.failure_type = v;
                    }
                }
                "scheduled_date" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.scheduled_date = v;
                    }
                }
                "auto_delete" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.auto_delete = v;
                    }
                }
                "failure_reason" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.failure_reason = v;
                    }
                }
                "email_to" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.email_to = v;
                    }
                }
                "email_cc" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.email_cc = v;
                    }
                }
                "reply_to" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.reply_to = v;
                    }
                }
                "headers" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.headers = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for Mail {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "Mail"
    }
}

impl backbone_core::PersistentEntity for Mail {
    fn write_protected_fields() -> &'static [&'static str] {
        &["state"]
    }
    fn state_fields() -> &'static [&'static str] {
        &["state"]
    }
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[backbone_core::Reference::new(
            "mail_message_id",
            "messaging.mail_messages",
            "id",
        )];
        REFERENCES
    }
    fn entity_id(&self) -> String {
        self.id.to_string()
    }
    fn set_entity_id(&mut self, id: String) {
        if let Ok(key) = uuid::Uuid::parse_str(&id) {
            self.id = key;
        }
    }
    fn created_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.created_at
    }
    fn set_created_at(&mut self, ts: chrono::DateTime<chrono::Utc>) {
        self.metadata.created_at = Some(ts);
    }
    fn updated_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.updated_at
    }
    fn set_updated_at(&mut self, ts: chrono::DateTime<chrono::Utc>) {
        self.metadata.updated_at = Some(ts);
    }
    fn deleted_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.deleted_at
    }
    fn set_deleted_at(&mut self, ts: Option<chrono::DateTime<chrono::Utc>>) {
        self.metadata.deleted_at = ts;
    }
}

impl backbone_orm::EntityRepoMeta for Mail {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("mail_message_id".to_string(), "uuid".to_string());
        m.insert("state".to_string(), "mail_state".to_string());
        m.insert("failure_type".to_string(), "mail_failure_type".to_string());
        m.insert("scheduled_date".to_string(), "timestamptz".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &[]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[("mailMessage", "mail_messages", "mailMessageId")]
    }
}

/// Builder for the `Mail` entity
///
/// Provides a fluent API for constructing `Mail` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct MailBuilder {
    mail_message_id: Option<Uuid>,
    state: Option<MailState>,
    failure_type: Option<MailFailureType>,
    scheduled_date: Option<DateTime<Utc>>,
    auto_delete: Option<bool>,
    failure_reason: Option<String>,
    email_to: Option<String>,
    email_cc: Option<String>,
    reply_to: Option<String>,
    headers: Option<serde_json::Value>,
}

impl MailBuilder {
    /// Set the `mail_message_id` field (required)
    #[must_use]
    pub fn mail_message_id(mut self, value: Uuid) -> Self {
        self.mail_message_id = Some(value);
        self
    }

    /// Set the `state` field (default: `MailState::default()`)
    #[must_use]
    pub fn state(mut self, value: MailState) -> Self {
        self.state = Some(value);
        self
    }

    /// Set the `failure_type` field (optional)
    #[must_use]
    pub fn failure_type(mut self, value: MailFailureType) -> Self {
        self.failure_type = Some(value);
        self
    }

    /// Set the `scheduled_date` field (optional)
    #[must_use]
    pub fn scheduled_date(mut self, value: DateTime<Utc>) -> Self {
        self.scheduled_date = Some(value);
        self
    }

    /// Set the `auto_delete` field (default: `false`)
    #[must_use]
    pub fn auto_delete(mut self, value: bool) -> Self {
        self.auto_delete = Some(value);
        self
    }

    /// Set the `failure_reason` field (optional)
    #[must_use]
    pub fn failure_reason(mut self, value: String) -> Self {
        self.failure_reason = Some(value);
        self
    }

    /// Set the `email_to` field (optional)
    #[must_use]
    pub fn email_to(mut self, value: String) -> Self {
        self.email_to = Some(value);
        self
    }

    /// Set the `email_cc` field (optional)
    #[must_use]
    pub fn email_cc(mut self, value: String) -> Self {
        self.email_cc = Some(value);
        self
    }

    /// Set the `reply_to` field (optional)
    #[must_use]
    pub fn reply_to(mut self, value: String) -> Self {
        self.reply_to = Some(value);
        self
    }

    /// Set the `headers` field (default: `serde_json::json!({})`)
    #[must_use]
    pub fn headers(mut self, value: serde_json::Value) -> Self {
        self.headers = Some(value);
        self
    }

    /// Build the `Mail` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<Mail, String> {
        let mail_message_id = self
            .mail_message_id
            .ok_or_else(|| "mail_message_id is required".to_string())?;

        Ok(Mail {
            id: Uuid::new_v4(),
            mail_message_id,
            state: self.state.unwrap_or_default(),
            failure_type: self.failure_type,
            scheduled_date: self.scheduled_date,
            auto_delete: self.auto_delete.unwrap_or(false),
            failure_reason: self.failure_reason,
            email_to: self.email_to,
            email_cc: self.email_cc,
            reply_to: self.reply_to,
            headers: self.headers.unwrap_or(serde_json::json!({})),
            metadata: AuditMetadata::default(),
        })
    }
}
