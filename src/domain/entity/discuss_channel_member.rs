use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::MemberCustomNotifications;
use super::SidebarFoldState;

/// Strongly-typed ID for `DiscussChannelMember`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DiscussChannelMemberId(pub Uuid);

impl DiscussChannelMemberId {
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

impl std::fmt::Display for DiscussChannelMemberId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for DiscussChannelMemberId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for DiscussChannelMemberId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<DiscussChannelMemberId> for Uuid {
    fn from(id: DiscussChannelMemberId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for DiscussChannelMemberId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for DiscussChannelMemberId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscussChannelMember {
    pub id: Uuid,
    pub channel_id: Uuid,
    pub partner_id: Option<Uuid>,
    pub guest_id: Option<Uuid>,
    pub fold_state: Option<SidebarFoldState>,
    pub fetched_message_id: Option<Uuid>,
    pub new_message_separator: Option<Uuid>,
    pub custom_notifications: Option<MemberCustomNotifications>,
    pub mute_until_dt: Option<DateTime<Utc>>,
    pub unpin_dt: Option<DateTime<Utc>>,
    pub last_seen_dt: Option<DateTime<Utc>>,
    pub message_unread_counter: i32,
    pub unread_counter: i32,
    pub message_follower_counter: i32,
    pub seen_message_id: Option<Uuid>,
    pub last_interest_dt: Option<DateTime<Utc>>,
    pub is_pinned: bool,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl DiscussChannelMember {
    /// Create a builder for `DiscussChannelMember`
    #[must_use]
    pub fn builder() -> DiscussChannelMemberBuilder {
        <DiscussChannelMemberBuilder as Default>::default()
    }

    /// Create a new `DiscussChannelMember` with required fields
    #[must_use]
    pub fn new(
        channel_id: Uuid,
        message_unread_counter: i32,
        unread_counter: i32,
        message_follower_counter: i32,
        is_pinned: bool,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            channel_id,
            partner_id: None,
            guest_id: None,
            fold_state: None,
            fetched_message_id: None,
            new_message_separator: None,
            custom_notifications: None,
            mute_until_dt: None,
            unpin_dt: None,
            last_seen_dt: None,
            message_unread_counter,
            unread_counter,
            message_follower_counter,
            seen_message_id: None,
            last_interest_dt: None,
            is_pinned,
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
    pub fn typed_id(&self) -> DiscussChannelMemberId {
        DiscussChannelMemberId(self.id)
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

    /// Set the `partner_id` field (chainable)
    #[must_use]
    pub fn with_partner_id(mut self, value: Uuid) -> Self {
        self.partner_id = Some(value);
        self
    }

    /// Set the `guest_id` field (chainable)
    #[must_use]
    pub fn with_guest_id(mut self, value: Uuid) -> Self {
        self.guest_id = Some(value);
        self
    }

    /// Set the `fold_state` field (chainable)
    #[must_use]
    pub fn with_fold_state(mut self, value: SidebarFoldState) -> Self {
        self.fold_state = Some(value);
        self
    }

    /// Set the `fetched_message_id` field (chainable)
    #[must_use]
    pub fn with_fetched_message_id(mut self, value: Uuid) -> Self {
        self.fetched_message_id = Some(value);
        self
    }

    /// Set the `new_message_separator` field (chainable)
    #[must_use]
    pub fn with_new_message_separator(mut self, value: Uuid) -> Self {
        self.new_message_separator = Some(value);
        self
    }

    /// Set the `custom_notifications` field (chainable)
    #[must_use]
    pub fn with_custom_notifications(mut self, value: MemberCustomNotifications) -> Self {
        self.custom_notifications = Some(value);
        self
    }

    /// Set the `mute_until_dt` field (chainable)
    #[must_use]
    pub fn with_mute_until_dt(mut self, value: DateTime<Utc>) -> Self {
        self.mute_until_dt = Some(value);
        self
    }

    /// Set the `unpin_dt` field (chainable)
    #[must_use]
    pub fn with_unpin_dt(mut self, value: DateTime<Utc>) -> Self {
        self.unpin_dt = Some(value);
        self
    }

    /// Set the `last_seen_dt` field (chainable)
    #[must_use]
    pub fn with_last_seen_dt(mut self, value: DateTime<Utc>) -> Self {
        self.last_seen_dt = Some(value);
        self
    }

    /// Set the `seen_message_id` field (chainable)
    #[must_use]
    pub fn with_seen_message_id(mut self, value: Uuid) -> Self {
        self.seen_message_id = Some(value);
        self
    }

    /// Set the `last_interest_dt` field (chainable)
    #[must_use]
    pub fn with_last_interest_dt(mut self, value: DateTime<Utc>) -> Self {
        self.last_interest_dt = Some(value);
        self
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "channel_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.channel_id = v;
                    }
                }
                "partner_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.partner_id = v;
                    }
                }
                "guest_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.guest_id = v;
                    }
                }
                "fold_state" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.fold_state = v;
                    }
                }
                "fetched_message_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.fetched_message_id = v;
                    }
                }
                "new_message_separator" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.new_message_separator = v;
                    }
                }
                "custom_notifications" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.custom_notifications = v;
                    }
                }
                "mute_until_dt" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.mute_until_dt = v;
                    }
                }
                "unpin_dt" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.unpin_dt = v;
                    }
                }
                "last_seen_dt" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.last_seen_dt = v;
                    }
                }
                "message_unread_counter" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.message_unread_counter = v;
                    }
                }
                "unread_counter" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.unread_counter = v;
                    }
                }
                "message_follower_counter" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.message_follower_counter = v;
                    }
                }
                "seen_message_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.seen_message_id = v;
                    }
                }
                "last_interest_dt" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.last_interest_dt = v;
                    }
                }
                "is_pinned" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.is_pinned = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for DiscussChannelMember {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "DiscussChannelMember"
    }
}

impl backbone_core::PersistentEntity for DiscussChannelMember {
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[
            backbone_core::Reference::new("channel_id", "messaging.discuss_channels", "id"),
            backbone_core::Reference::new("partner_id", "parties", "id"),
            backbone_core::Reference::new("guest_id", "messaging.mail_guests", "id"),
            backbone_core::Reference::new("fetched_message_id", "messaging.mail_messages", "id"),
            backbone_core::Reference::new("new_message_separator", "messaging.mail_messages", "id"),
            backbone_core::Reference::new("seen_message_id", "messaging.mail_messages", "id"),
        ];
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

impl backbone_orm::EntityRepoMeta for DiscussChannelMember {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("channel_id".to_string(), "uuid".to_string());
        m.insert("partner_id".to_string(), "uuid".to_string());
        m.insert("guest_id".to_string(), "uuid".to_string());
        m.insert("fetched_message_id".to_string(), "uuid".to_string());
        m.insert("seen_message_id".to_string(), "uuid".to_string());
        m.insert("fold_state".to_string(), "sidebar_fold_state".to_string());
        m.insert(
            "custom_notifications".to_string(),
            "member_custom_notifications".to_string(),
        );
        m.insert("mute_until_dt".to_string(), "timestamptz".to_string());
        m.insert("unpin_dt".to_string(), "timestamptz".to_string());
        m.insert("last_seen_dt".to_string(), "timestamptz".to_string());
        m.insert("last_interest_dt".to_string(), "timestamptz".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &[]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[
            ("channel", "discuss_channels", "channelId"),
            ("guest", "mail_guests", "guestId"),
            ("fetchedMessage", "mail_messages", "fetchedMessageId"),
            (
                "newMessageSeparatorMailMessage",
                "mail_messages",
                "newMessageSeparator",
            ),
            ("seenMessage", "mail_messages", "seenMessageId"),
        ]
    }
}

/// Builder for the `DiscussChannelMember` entity
///
/// Provides a fluent API for constructing `DiscussChannelMember` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct DiscussChannelMemberBuilder {
    channel_id: Option<Uuid>,
    partner_id: Option<Uuid>,
    guest_id: Option<Uuid>,
    fold_state: Option<SidebarFoldState>,
    fetched_message_id: Option<Uuid>,
    new_message_separator: Option<Uuid>,
    custom_notifications: Option<MemberCustomNotifications>,
    mute_until_dt: Option<DateTime<Utc>>,
    unpin_dt: Option<DateTime<Utc>>,
    last_seen_dt: Option<DateTime<Utc>>,
    message_unread_counter: Option<i32>,
    unread_counter: Option<i32>,
    message_follower_counter: Option<i32>,
    seen_message_id: Option<Uuid>,
    last_interest_dt: Option<DateTime<Utc>>,
    is_pinned: Option<bool>,
}

impl DiscussChannelMemberBuilder {
    /// Set the `channel_id` field (required)
    #[must_use]
    pub fn channel_id(mut self, value: Uuid) -> Self {
        self.channel_id = Some(value);
        self
    }

    /// Set the `partner_id` field (optional)
    #[must_use]
    pub fn partner_id(mut self, value: Uuid) -> Self {
        self.partner_id = Some(value);
        self
    }

    /// Set the `guest_id` field (optional)
    #[must_use]
    pub fn guest_id(mut self, value: Uuid) -> Self {
        self.guest_id = Some(value);
        self
    }

    /// Set the `fold_state` field (optional)
    #[must_use]
    pub fn fold_state(mut self, value: SidebarFoldState) -> Self {
        self.fold_state = Some(value);
        self
    }

    /// Set the `fetched_message_id` field (optional)
    #[must_use]
    pub fn fetched_message_id(mut self, value: Uuid) -> Self {
        self.fetched_message_id = Some(value);
        self
    }

    /// Set the `new_message_separator` field (optional)
    #[must_use]
    pub fn new_message_separator(mut self, value: Uuid) -> Self {
        self.new_message_separator = Some(value);
        self
    }

    /// Set the `custom_notifications` field (optional)
    #[must_use]
    pub fn custom_notifications(mut self, value: MemberCustomNotifications) -> Self {
        self.custom_notifications = Some(value);
        self
    }

    /// Set the `mute_until_dt` field (optional)
    #[must_use]
    pub fn mute_until_dt(mut self, value: DateTime<Utc>) -> Self {
        self.mute_until_dt = Some(value);
        self
    }

    /// Set the `unpin_dt` field (optional)
    #[must_use]
    pub fn unpin_dt(mut self, value: DateTime<Utc>) -> Self {
        self.unpin_dt = Some(value);
        self
    }

    /// Set the `last_seen_dt` field (optional)
    #[must_use]
    pub fn last_seen_dt(mut self, value: DateTime<Utc>) -> Self {
        self.last_seen_dt = Some(value);
        self
    }

    /// Set the `message_unread_counter` field (default: `0`)
    #[must_use]
    pub fn message_unread_counter(mut self, value: i32) -> Self {
        self.message_unread_counter = Some(value);
        self
    }

    /// Set the `unread_counter` field (default: `0`)
    #[must_use]
    pub fn unread_counter(mut self, value: i32) -> Self {
        self.unread_counter = Some(value);
        self
    }

    /// Set the `message_follower_counter` field (default: `0`)
    #[must_use]
    pub fn message_follower_counter(mut self, value: i32) -> Self {
        self.message_follower_counter = Some(value);
        self
    }

    /// Set the `seen_message_id` field (optional)
    #[must_use]
    pub fn seen_message_id(mut self, value: Uuid) -> Self {
        self.seen_message_id = Some(value);
        self
    }

    /// Set the `last_interest_dt` field (optional)
    #[must_use]
    pub fn last_interest_dt(mut self, value: DateTime<Utc>) -> Self {
        self.last_interest_dt = Some(value);
        self
    }

    /// Set the `is_pinned` field (default: `false`)
    #[must_use]
    pub fn is_pinned(mut self, value: bool) -> Self {
        self.is_pinned = Some(value);
        self
    }

    /// Build the `DiscussChannelMember` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<DiscussChannelMember, String> {
        let channel_id = self
            .channel_id
            .ok_or_else(|| "channel_id is required".to_string())?;

        Ok(DiscussChannelMember {
            id: Uuid::new_v4(),
            channel_id,
            partner_id: self.partner_id,
            guest_id: self.guest_id,
            fold_state: self.fold_state,
            fetched_message_id: self.fetched_message_id,
            new_message_separator: self.new_message_separator,
            custom_notifications: self.custom_notifications,
            mute_until_dt: self.mute_until_dt,
            unpin_dt: self.unpin_dt,
            last_seen_dt: self.last_seen_dt,
            message_unread_counter: self.message_unread_counter.unwrap_or(0),
            unread_counter: self.unread_counter.unwrap_or(0),
            message_follower_counter: self.message_follower_counter.unwrap_or(0),
            seen_message_id: self.seen_message_id,
            last_interest_dt: self.last_interest_dt,
            is_pinned: self.is_pinned.unwrap_or(false),
            metadata: AuditMetadata::default(),
        })
    }
}
