use entities::reading_note;
use use_cases::journal::reading_notes::types::ReadingNoteVisible;

pub trait IntoReadingNoteResponse {
    fn into_reading_note_visible(self) -> ReadingNoteVisible;
}

impl IntoReadingNoteResponse for reading_note::Model {
    fn into_reading_note_visible(self) -> ReadingNoteVisible {
        ReadingNoteVisible {
            id: self.id,
            title: self.title,
            page_number: self.page_number,
            text: self.text,
            date: self.date,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}
