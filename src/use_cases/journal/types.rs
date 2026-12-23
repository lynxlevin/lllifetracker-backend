use domain_services::journal_service::TagVisible;
pub use domain_services::journal_service::{
    DiaryVisibleWithTags, ReadingNoteVisibleWithTags, ThinkingNoteVisibleWithTags,
};
use entities::{diary, reading_note, thinking_note, JournalKind};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct JournalVisibleWithTags {
    pub diary: Option<DiaryVisibleWithTags>,
    pub reading_note: Option<ReadingNoteVisibleWithTags>,
    pub thinking_note: Option<ThinkingNoteVisibleWithTags>,
    pub kind: JournalKind,
}
impl From<(diary::Model, Vec<TagVisible>)> for JournalVisibleWithTags {
    fn from(value: (diary::Model, Vec<TagVisible>)) -> Self {
        let (d, tags) = value;
        Self {
            diary: Some(DiaryVisibleWithTags { id: d.id, text: d.text, date: d.date, tags }),
            reading_note: None,
            thinking_note: None,
            kind: JournalKind::Diary,
        }
    }
}
impl From<(reading_note::Model, Vec<TagVisible>)> for JournalVisibleWithTags {
    fn from(value: (reading_note::Model, Vec<TagVisible>)) -> Self {
        let (r, tags) = value;
        Self {
            diary: None,
            reading_note: Some(ReadingNoteVisibleWithTags {
                id: r.id,
                title: r.title,
                page_number: r.page_number,
                text: r.text,
                date: r.date,
                created_at: r.created_at,
                updated_at: r.updated_at,
                tags,
            }),
            thinking_note: None,
            kind: JournalKind::ReadingNote,
        }
    }
}
impl From<(thinking_note::Model, Vec<TagVisible>)> for JournalVisibleWithTags {
    fn from(value: (thinking_note::Model, Vec<TagVisible>)) -> Self {
        let (t, tags) = value;
        Self {
            diary: None,
            reading_note: None,
            thinking_note: Some(ThinkingNoteVisibleWithTags {
                id: t.id,
                question: t.question,
                thought: t.thought,
                answer: t.answer,
                resolved_at: t.resolved_at,
                created_at: t.created_at,
                updated_at: t.updated_at,
                tags,
            }),
            kind: JournalKind::ThinkingNote,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JournalSearchRequest {
    pub text: Option<String>,
    pub tag_ids: Vec<uuid::Uuid>,
}
