use db_adapters::{
    reading_note_adapter::ReadingNoteWithTag, tag_adapter::TagWithName, thinking_note_adapter::ThinkingNoteWithTag,
};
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

impl Into<TagVisible> for &ReadingNoteWithTag {
    /// Unsafe: panics if tag_id, tag_name, tag_type, tag_created_at are None.
    fn into(self) -> TagVisible {
        TagVisible {
            id: self.tag_id.unwrap(),
            name: self.tag_name.clone().unwrap(),
            r#type: self.tag_type.clone().unwrap(),
            created_at: self.tag_created_at.unwrap(),
        }
    }
}

impl Into<TagVisible> for &ThinkingNoteWithTag {
    /// Unsafe: panics if tag_id, tag_name, tag_type, tag_created_at are None.
    fn into(self) -> TagVisible {
        TagVisible {
            id: self.tag_id.unwrap(),
            name: self.tag_name.clone().unwrap(),
            r#type: self.tag_type.clone().unwrap(),
            created_at: self.tag_created_at.unwrap(),
        }
    }
}
impl From<TagWithName> for TagVisible {
    fn from(value: TagWithName) -> Self {
        Self { id: value.id, name: value.name, r#type: value.r#type, created_at: value.created_at }
    }
}
