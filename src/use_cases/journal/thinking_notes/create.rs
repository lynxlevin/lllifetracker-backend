use domain_services::{
    thinking_note_service::{
        ThinkingNoteCreateWithTagsParams, ThinkingNoteService, ThinkingNoteServiceError,
        ThinkingNoteServiceMutation,
    },
    Db,
};
use entities::user as user_entity;
use thiserror::Error;

use crate::journal::thinking_notes::types::{ThinkingNoteCreateRequest, ThinkingNoteVisible};

#[derive(Debug, Error)]
pub enum CreateThinkingNoteError {
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ThinkingNoteServiceError> for CreateThinkingNoteError {
    fn from(e: ThinkingNoteServiceError) -> Self {
        match e {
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
        params.question.is_some = params.question.is_some(),
        params.thought.is_some = params.thought.is_some(),
        params.answer.is_some = params.answer.is_some(),
        params.tag_ids.len = params.tag_ids.len(),
    ),
    skip_all
)]
pub async fn create_thinking_note<'a>(
    user: user_entity::Model,
    params: ThinkingNoteCreateRequest,
    db: &Db,
) -> Result<ThinkingNoteVisible, CreateThinkingNoteError> {
    let thinking_note_service = ThinkingNoteService::init(db);
    let thinking_note = thinking_note_service
        .create_with_tags(ThinkingNoteCreateWithTagsParams {
            question: params.question,
            thought: params.thought,
            answer: params.answer,
            tag_ids: params.tag_ids,
            user_id: user.id,
        })
        .await?;

    Ok(ThinkingNoteVisible::from(thinking_note))
}
