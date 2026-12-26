pub use domain_services::journal_service::{
    DiaryVisibleWithTags, ReadingNoteVisibleWithTags, ThinkingNoteVisibleWithTags,
};
use entities::JournalKind;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct JournalVisibleWithTags {
    pub diary: Option<DiaryVisibleWithTags>,
    pub reading_note: Option<ReadingNoteVisibleWithTags>,
    pub thinking_note: Option<ThinkingNoteVisibleWithTags>,
    pub kind: JournalKind,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JournalSearchRequest {
    pub text: Option<String>,
    pub tag_ids: Vec<uuid::Uuid>,
}
