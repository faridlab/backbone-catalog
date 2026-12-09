use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::CatalogStatus;
use super::UomType;

/// Strongly-typed ID for `Uom`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UomId(pub Uuid);

impl UomId {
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

impl std::fmt::Display for UomId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for UomId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for UomId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<UomId> for Uuid {
    fn from(id: UomId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for UomId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for UomId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Uom {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub uom_type: UomType,
    pub decimal_places: i32,
    pub relative_uom_id: Option<Uuid>,
    pub relative_factor: Option<Decimal>,
    pub factor: Decimal,
    pub is_protected: bool,
    pub status: CatalogStatus,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl Uom {
    /// Create a builder for `Uom`
    #[must_use]
    pub fn builder() -> UomBuilder {
        <UomBuilder as Default>::default()
    }

    /// Create a new `Uom` with required fields
    #[must_use]
    pub fn new(
        code: String,
        name: String,
        uom_type: UomType,
        decimal_places: i32,
        factor: Decimal,
        is_protected: bool,
        status: CatalogStatus,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            code,
            name,
            uom_type,
            decimal_places,
            relative_uom_id: None,
            relative_factor: None,
            factor,
            is_protected,
            status,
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
    pub fn typed_id(&self) -> UomId {
        UomId(self.id)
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

    /// Get the current status
    #[must_use]
    pub fn status(&self) -> &CatalogStatus {
        &self.status
    }

    // ==========================================================
    // Fluent Setters (with_* for optional fields)
    // ==========================================================

    /// Set the `relative_uom_id` field (chainable)
    #[must_use]
    pub fn with_relative_uom_id(mut self, value: Uuid) -> Self {
        self.relative_uom_id = Some(value);
        self
    }

    /// Set the `relative_factor` field (chainable)
    #[must_use]
    pub fn with_relative_factor(mut self, value: Decimal) -> Self {
        self.relative_factor = Some(value);
        self
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "code" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.code = v;
                    }
                }
                "name" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.name = v;
                    }
                }
                "uom_type" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.uom_type = v;
                    }
                }
                "decimal_places" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.decimal_places = v;
                    }
                }
                "relative_uom_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.relative_uom_id = v;
                    }
                }
                "relative_factor" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.relative_factor = v;
                    }
                }
                "factor" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.factor = v;
                    }
                }
                "is_protected" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.is_protected = v;
                    }
                }
                "status" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.status = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for Uom {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "Uom"
    }
}

impl backbone_core::PersistentEntity for Uom {
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[backbone_core::Reference::new(
            "relative_uom_id",
            "catalog.uoms",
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

impl backbone_orm::EntityRepoMeta for Uom {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("relative_uom_id".to_string(), "uuid".to_string());
        m.insert("uom_type".to_string(), "uom_type".to_string());
        m.insert("status".to_string(), "catalog_status".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &["code", "name"]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[("relativeUom", "uoms", "relativeUomId")]
    }
}

/// Builder for the `Uom` entity
///
/// Provides a fluent API for constructing `Uom` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct UomBuilder {
    code: Option<String>,
    name: Option<String>,
    uom_type: Option<UomType>,
    decimal_places: Option<i32>,
    relative_uom_id: Option<Uuid>,
    relative_factor: Option<Decimal>,
    factor: Option<Decimal>,
    is_protected: Option<bool>,
    status: Option<CatalogStatus>,
}

impl UomBuilder {
    /// Set the `code` field (required)
    #[must_use]
    pub fn code(mut self, value: String) -> Self {
        self.code = Some(value);
        self
    }

    /// Set the `name` field (required)
    #[must_use]
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    /// Set the `uom_type` field (default: `UomType::default()`)
    #[must_use]
    pub fn uom_type(mut self, value: UomType) -> Self {
        self.uom_type = Some(value);
        self
    }

    /// Set the `decimal_places` field (default: `0`)
    #[must_use]
    pub fn decimal_places(mut self, value: i32) -> Self {
        self.decimal_places = Some(value);
        self
    }

    /// Set the `relative_uom_id` field (optional)
    #[must_use]
    pub fn relative_uom_id(mut self, value: Uuid) -> Self {
        self.relative_uom_id = Some(value);
        self
    }

    /// Set the `relative_factor` field (optional)
    #[must_use]
    pub fn relative_factor(mut self, value: Decimal) -> Self {
        self.relative_factor = Some(value);
        self
    }

    /// Set the `factor` field (default: `Decimal::from(1)`)
    #[must_use]
    pub fn factor(mut self, value: Decimal) -> Self {
        self.factor = Some(value);
        self
    }

    /// Set the `is_protected` field (default: `false`)
    #[must_use]
    pub fn is_protected(mut self, value: bool) -> Self {
        self.is_protected = Some(value);
        self
    }

    /// Set the `status` field (default: `CatalogStatus::default()`)
    #[must_use]
    pub fn status(mut self, value: CatalogStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Build the `Uom` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<Uom, String> {
        let code = self.code.ok_or_else(|| "code is required".to_string())?;
        let name = self.name.ok_or_else(|| "name is required".to_string())?;

        Ok(Uom {
            id: Uuid::new_v4(),
            code,
            name,
            uom_type: self.uom_type.unwrap_or_default(),
            decimal_places: self.decimal_places.unwrap_or(0),
            relative_uom_id: self.relative_uom_id,
            relative_factor: self.relative_factor,
            factor: self.factor.unwrap_or(Decimal::from(1)),
            is_protected: self.is_protected.unwrap_or(false),
            status: self.status.unwrap_or_default(),
            metadata: AuditMetadata::default(),
        })
    }
}
