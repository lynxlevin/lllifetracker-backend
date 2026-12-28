use domain_services::{
    thinking_note_service::{
        ThinkingNoteService, ThinkingNoteServiceError, ThinkingNoteServiceMutation,
        ThinkingNoteUpdateWithTagsParams,
    },
    Db,
};
use db_adapters::user_adapter::Model as UserModel;
use thiserror::Error;
use uuid::Uuid;

use crate::journal::thinking_notes::types::{ThinkingNoteUpdateRequest, ThinkingNoteVisible};

#[derive(Debug, Error)]
pub enum UpdateThinkingNoteError {
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ThinkingNoteServiceError> for UpdateThinkingNoteError {
    fn from(e: ThinkingNoteServiceError) -> Self {
        match e {
            ThinkingNoteServiceError::ThinkingNoteNotFound() => {
                Self::NotFound("ThinkingNote not found.".to_string())
            }
            ThinkingNoteServiceError::InvalidTagId() => {
                Self::ValidationError("Invalid tag_id requested".to_string())
            }
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        thinking_note_id = thinking_note_id.to_string(),
        params.question.is_some = params.question.is_some(),
        params.thought.is_some = params.thought.is_some(),
        params.answer.is_some = params.answer.is_some(),
        params.tag_ids.len = params.tag_ids.len(),
        params.resolved_at.is_some = params.resolved_at.is_some(),
    ),
    skip_all
)]
pub async fn update_thinking_note<'a>(
    user: UserModel,
    params: ThinkingNoteUpdateRequest,
    thinking_note_id: Uuid,
    db: &Db,
) -> Result<ThinkingNoteVisible, UpdateThinkingNoteError> {
    let thinking_note_service = ThinkingNoteService::init(db);
    let thinking_note = thinking_note_service
        .update_with_tags(ThinkingNoteUpdateWithTagsParams {
            question: params.question,
            thought: params.thought,
            answer: params.answer,
            resolved_at: params.resolved_at,
            tag_ids: params.tag_ids,
            thinking_note_id,
            user_id: user.id,
        })
        .await?;

    Ok(ThinkingNoteVisible {
        id: thinking_note.id,
        question: thinking_note.question,
        thought: thinking_note.thought,
        answer: thinking_note.answer,
        resolved_at: thinking_note.resolved_at,
        created_at: thinking_note.created_at,
        updated_at: thinking_note.updated_at,
    })
}
