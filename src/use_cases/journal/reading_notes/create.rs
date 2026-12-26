use db_adapters::user_adapter::Model as UserModel;
use domain_services::{
    reading_note_service::{
        ReadingNoteCreateWithTagsParams, ReadingNoteService, ReadingNoteServiceError, ReadingNoteServiceMutation,
    },
    Db,
};
use thiserror::Error;

use crate::journal::reading_notes::types::{ReadingNoteCreateRequest, ReadingNoteVisible};

#[derive(Debug, Error)]
pub enum CreateReadingNoteError {
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ReadingNoteServiceError> for CreateReadingNoteError {
    fn from(e: ReadingNoteServiceError) -> Self {
        match e {
            ReadingNoteServiceError::InvalidTagId() => {
                Self::ValidationError("Invalid tag_id requested".to_string())
            }
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        params.title.len = params.title.len(),
        params.page_number = params.page_number,
        params.text.len = params.text.len(),
        params.date = params.date.to_string(),
        params.tag_ids.len = params.tag_ids.len(),
    ),
    skip_all
)]
pub async fn create_reading_note<'a>(
    user: UserModel,
    params: ReadingNoteCreateRequest,
    db: &Db,
) -> Result<ReadingNoteVisible, CreateReadingNoteError> {
    let reading_note_service = ReadingNoteService::init(db);
    let reading_note = reading_note_service
        .create_with_tags(ReadingNoteCreateWithTagsParams {
            title: params.title.clone(),
            page_number: params.page_number,
            text: params.text.clone(),
            date: params.date,
            tag_ids: params.tag_ids,
            user_id: user.id,
        })
        .await?;

    Ok(ReadingNoteVisible {
        id: reading_note.id,
        title: reading_note.title,
        page_number: reading_note.page_number,
        text: reading_note.text,
        date: reading_note.date,
        created_at: reading_note.created_at,
        updated_at: reading_note.updated_at,
    })
}
