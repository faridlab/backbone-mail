use super::AuditMetadata;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed ID for `MailActivityPlan`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MailActivityPlanId(pub Uuid);

impl MailActivityPlanId {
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

impl std::fmt::Display for MailActivityPlanId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for MailActivityPlanId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for MailActivityPlanId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<MailActivityPlanId> for Uuid {
    fn from(id: MailActivityPlanId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for MailActivityPlanId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for MailActivityPlanId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailActivityPlan {
    pub id: Uuid,
    pub name: String,
    pub res_model: Option<String>,
    pub res_model_id: Option<Uuid>,
    pub active: bool,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl MailActivityPlan {
    /// Create a builder for `MailActivityPlan`
    #[must_use]
    pub fn builder() -> MailActivityPlanBuilder {
        <MailActivityPlanBuilder as Default>::default()
    }

    /// Create a new `MailActivityPlan` with required fields
    #[must_use]
    pub fn new(name: String, active: bool) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            res_model: None,
            res_model_id: None,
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
    pub fn typed_id(&self) -> MailActivityPlanId {
        MailActivityPlanId(self.id)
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

    /// Set the `res_model` field (chainable)
    #[must_use]
    pub fn with_res_model(mut self, value: String) -> Self {
        self.res_model = Some(value);
        self
    }

    /// Set the `res_model_id` field (chainable)
    #[must_use]
    pub fn with_res_model_id(mut self, value: Uuid) -> Self {
        self.res_model_id = Some(value);
        self
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "name" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.name = v;
                    }
                }
                "res_model" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.res_model = v;
                    }
                }
                "res_model_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.res_model_id = v;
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

impl super::Entity for MailActivityPlan {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "MailActivityPlan"
    }
}

impl backbone_core::PersistentEntity for MailActivityPlan {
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

impl backbone_orm::EntityRepoMeta for MailActivityPlan {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("res_model_id".to_string(), "uuid".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &["name"]
    }
}

/// Builder for the `MailActivityPlan` entity
///
/// Provides a fluent API for constructing `MailActivityPlan` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct MailActivityPlanBuilder {
    name: Option<String>,
    res_model: Option<String>,
    res_model_id: Option<Uuid>,
    active: Option<bool>,
}

impl MailActivityPlanBuilder {
    /// Set the `name` field (required)
    #[must_use]
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    /// Set the `res_model` field (optional)
    #[must_use]
    pub fn res_model(mut self, value: String) -> Self {
        self.res_model = Some(value);
        self
    }

    /// Set the `res_model_id` field (optional)
    #[must_use]
    pub fn res_model_id(mut self, value: Uuid) -> Self {
        self.res_model_id = Some(value);
        self
    }

    /// Set the `active` field (default: `true`)
    #[must_use]
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }

    /// Build the `MailActivityPlan` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<MailActivityPlan, String> {
        let name = self.name.ok_or_else(|| "name is required".to_string())?;

        Ok(MailActivityPlan {
            id: Uuid::new_v4(),
            name,
            res_model: self.res_model,
            res_model_id: self.res_model_id,
            active: self.active.unwrap_or(true),
            metadata: AuditMetadata::default(),
        })
    }
}
