use domain_services::{
    thinking_note_service::{ThinkingNoteService, ThinkingNoteServiceError, ThinkingNoteServiceMutation},
    Db,
};
use db_adapters::user_adapter::Model as UserModel;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum DeleteThinkingNoteError {
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ThinkingNoteServiceError> for DeleteThinkingNoteError {
    fn from(e: ThinkingNoteServiceError) -> Self {
        match e {
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        thinking_note_id = thinking_note_id.to_string(),
    ),
    skip_all
)]
pub async fn delete_thinking_note<'a>(
    user: UserModel,
    thinking_note_id: Uuid,
    db: &Db,
) -> Result<(), DeleteThinkingNoteError> {
    let thinking_note_service = ThinkingNoteService::init(db);
    thinking_note_service.delete(thinking_note_id, user.id).await?;
    Ok(())
}
