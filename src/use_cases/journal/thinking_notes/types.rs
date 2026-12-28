use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct ThinkingNoteVisible {
    pub id: Uuid,
    pub question: Option<String>,
    pub thought: Option<String>,
    pub answer: Option<String>,
    pub resolved_at: Option<DateTime<FixedOffset>>,
    pub created_at: DateTime<FixedOffset>,
    pub updated_at: DateTime<FixedOffset>,
}

#[derive(Deserialize, Debug, Serialize, Default)]
pub struct ThinkingNoteCreateRequest {
    pub question: Option<String>,
    pub thought: Option<String>,
    pub answer: Option<String>,
    pub tag_ids: Vec<uuid::Uuid>,
}

#[derive(Deserialize, Debug, Serialize, Default)]
pub struct ThinkingNoteUpdateRequest {
    pub question: Option<String>,
    pub thought: Option<String>,
    pub answer: Option<String>,
    pub tag_ids: Vec<uuid::Uuid>,
    pub resolved_at: Option<DateTime<FixedOffset>>,
}
