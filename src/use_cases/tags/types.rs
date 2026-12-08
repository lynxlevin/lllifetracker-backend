use db_adapters::tag_adapter::TagWithName;
use entities::tag::{Model, TagType};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TagCreateRequest {
    pub name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TagUpdateRequest {
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct TagVisible {
    pub id: uuid::Uuid,
    pub name: String,
    pub r#type: TagType,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
}
impl From<(&Model, String)> for TagVisible {
    fn from(value: (&Model, String)) -> Self {
        Self { id: value.0.id, name: value.1, r#type: value.0.r#type.clone(), created_at: value.0.created_at }
    }
}
impl From<TagWithName> for TagVisible {
    fn from(value: TagWithName) -> Self {
        Self { id: value.id, name: value.name, r#type: value.r#type, created_at: value.created_at }
    }
}
