use super::AuditMetadata;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed ID for `MailGatewayAllowed`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MailGatewayAllowedId(pub Uuid);

impl MailGatewayAllowedId {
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

impl std::fmt::Display for MailGatewayAllowedId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for MailGatewayAllowedId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for MailGatewayAllowedId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<MailGatewayAllowedId> for Uuid {
    fn from(id: MailGatewayAllowedId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for MailGatewayAllowedId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for MailGatewayAllowedId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailGatewayAllowed {
    pub id: Uuid,
    pub fetchmail_server_id: Option<Uuid>,
    pub pattern: String,
    pub active: bool,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl MailGatewayAllowed {
    /// Create a builder for `MailGatewayAllowed`
    #[must_use]
    pub fn builder() -> MailGatewayAllowedBuilder {
        <MailGatewayAllowedBuilder as Default>::default()
    }

    /// Create a new `MailGatewayAllowed` with required fields
    #[must_use]
    pub fn new(pattern: String, active: bool) -> Self {
        Self {
            id: Uuid::new_v4(),
            fetchmail_server_id: None,
            pattern,
            active,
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
    pub fn typed_id(&self) -> MailGatewayAllowedId {
        MailGatewayAllowedId(self.id)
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

    /// Set the `fetchmail_server_id` field (chainable)
    #[must_use]
    pub fn with_fetchmail_server_id(mut self, value: Uuid) -> Self {
        self.fetchmail_server_id = Some(value);
        self
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "fetchmail_server_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.fetchmail_server_id = v;
                    }
                }
                "pattern" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.pattern = v;
                    }
                }
                "active" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.active = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for MailGatewayAllowed {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "MailGatewayAllowed"
    }
}

impl backbone_core::PersistentEntity for MailGatewayAllowed {
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[backbone_core::Reference::new(
            "fetchmail_server_id",
            "messaging.fetchmail_servers",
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

impl backbone_orm::EntityRepoMeta for MailGatewayAllowed {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("fetchmail_server_id".to_string(), "uuid".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &["pattern"]
    }
    fn relation_secret_fields(relation: &str) -> &'static [&'static str] {
        match relation {
            "fetchmailServer" => &["tokenHash"],
            _ => &[],
        }
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[("fetchmailServer", "fetchmail_servers", "fetchmailServerId")]
    }
}

/// Builder for the `MailGatewayAllowed` entity
///
/// Provides a fluent API for constructing `MailGatewayAllowed` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct MailGatewayAllowedBuilder {
    fetchmail_server_id: Option<Uuid>,
    pattern: Option<String>,
    active: Option<bool>,
}

impl MailGatewayAllowedBuilder {
    /// Set the `fetchmail_server_id` field (optional)
    #[must_use]
    pub fn fetchmail_server_id(mut self, value: Uuid) -> Self {
        self.fetchmail_server_id = Some(value);
        self
    }

    /// Set the `pattern` field (required)
    #[must_use]
    pub fn pattern(mut self, value: String) -> Self {
        self.pattern = Some(value);
        self
    }

    /// Set the `active` field (default: `true`)
    #[must_use]
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }

    /// Build the `MailGatewayAllowed` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<MailGatewayAllowed, String> {
        let pattern = self
            .pattern
            .ok_or_else(|| "pattern is required".to_string())?;

        Ok(MailGatewayAllowed {
            id: Uuid::new_v4(),
            fetchmail_server_id: self.fetchmail_server_id,
            pattern,
            active: self.active.unwrap_or(true),
            metadata: AuditMetadata::default(),
        })
    }
}
