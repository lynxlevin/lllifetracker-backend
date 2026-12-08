use domain_services::{
    reading_note_service::{ReadingNoteService, ReadingNoteServiceError, ReadingNoteServiceMutation},
    Db,
};
use entities::user as user_entity;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum DeleteReadingNoteError {
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ReadingNoteServiceError> for DeleteReadingNoteError {
    fn from(e: ReadingNoteServiceError) -> Self {
        match e {
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        reading_note_id = reading_note_id.to_string(),
    ),
    skip_all
)]
pub async fn delete_reading_note<'a>(
    user: user_entity::Model,
    reading_note_id: Uuid,
    db: &Db,
) -> Result<(), DeleteReadingNoteError> {
    let reading_note_service = ReadingNoteService::init(db);
    reading_note_service.delete(reading_note_id, user.id).await?;
    Ok(())
}
