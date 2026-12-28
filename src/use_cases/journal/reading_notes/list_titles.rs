use db_adapters::user_adapter::Model as UserModel;
use domain_services::{
    reading_note_service::{ReadingNoteService, ReadingNoteServiceError, ReadingNoteServiceQuery},
    Db,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ListReadingNoteTitlesError {
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ReadingNoteServiceError> for ListReadingNoteTitlesError {
    fn from(e: ReadingNoteServiceError) -> Self {
        match e {
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
    ),
    skip_all
)]
pub async fn list_reading_note_titles<'a>(
    user: UserModel,
    db: &Db,
) -> Result<Vec<String>, ListReadingNoteTitlesError> {
    let reading_note_service = ReadingNoteService::init(db);
    let titles = reading_note_service.list_titles(user.id).await?;
    Ok(titles)
}
