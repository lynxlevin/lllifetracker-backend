use entities::{diary, reading_note, thinking_note, JournalKind};
use use_cases::{
    journal::types::{
        DiaryVisibleWithTags, JournalVisibleWithTags, ReadingNoteVisibleWithTags, ThinkingNoteVisibleWithTags,
    },
    tags::types::TagVisible,
};

pub trait IntoJournalResponse {
    fn into_journal(self, tags: Vec<TagVisible>) -> JournalVisibleWithTags;
}

impl IntoJournalResponse for diary::Model {
    fn into_journal(self, tags: Vec<TagVisible>) -> JournalVisibleWithTags {
        JournalVisibleWithTags {
            diary: Some(DiaryVisibleWithTags { id: self.id, text: self.text, date: self.date, tags }),
            reading_note: None,
            thinking_note: None,
            kind: JournalKind::Diary,
        }
    }
}
impl IntoJournalResponse for reading_note::Model {
    fn into_journal(self, tags: Vec<TagVisible>) -> JournalVisibleWithTags {
        JournalVisibleWithTags {
            diary: None,
            reading_note: Some(ReadingNoteVisibleWithTags {
                id: self.id,
                title: self.title,
                page_number: self.page_number,
                text: self.text,
                date: self.date,
                created_at: self.created_at,
                updated_at: self.updated_at,
                tags,
            }),
            thinking_note: None,
            kind: JournalKind::ReadingNote,
        }
    }
}
impl IntoJournalResponse for thinking_note::Model {
    fn into_journal(self, tags: Vec<TagVisible>) -> JournalVisibleWithTags {
        JournalVisibleWithTags {
            diary: None,
            reading_note: None,
            thinking_note: Some(ThinkingNoteVisibleWithTags {
                id: self.id,
                question: self.question,
                thought: self.thought,
                answer: self.answer,
                resolved_at: self.resolved_at,
                created_at: self.created_at,
                updated_at: self.updated_at,
                tags,
            }),
            kind: JournalKind::ThinkingNote,
        }
    }
}
