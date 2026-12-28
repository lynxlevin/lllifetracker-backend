use entities::thinking_note;
use use_cases::journal::thinking_notes::types::ThinkingNoteVisible;

pub trait IntoThinkingNoteResponse {
    fn into_thinking_note_visible(self) -> ThinkingNoteVisible;
}

impl IntoThinkingNoteResponse for thinking_note::Model {
    fn into_thinking_note_visible(self) -> ThinkingNoteVisible {
        ThinkingNoteVisible {
            id: self.id,
            question: self.question,
            thought: self.thought,
            answer: self.answer,
            resolved_at: self.resolved_at,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}
