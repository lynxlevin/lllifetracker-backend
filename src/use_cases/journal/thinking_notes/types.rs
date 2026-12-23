use chrono::{DateTime, FixedOffset};
use entities::{prelude::ThinkingNote, thinking_note};
use sea_orm::DerivePartialModel;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, DerivePartialModel, PartialEq, Debug)]
#[sea_orm(entity = "ThinkingNote")]
pub struct ThinkingNoteVisible {
    pub id: Uuid,
    pub question: Option<String>,
    pub thought: Option<String>,
    pub answer: Option<String>,
    pub resolved_at: Option<DateTime<FixedOffset>>,
    pub created_at: DateTime<FixedOffset>,
    pub updated_at: DateTime<FixedOffset>,
}

impl From<thinking_note::Model> for ThinkingNoteVisible {
    fn from(item: thinking_note::Model) -> Self {
        ThinkingNoteVisible {
            id: item.id,
            question: item.question,
            thought: item.thought,
            answer: item.answer,
            resolved_at: item.resolved_at,
            created_at: item.created_at,
            updated_at: item.updated_at,
        }
    }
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
