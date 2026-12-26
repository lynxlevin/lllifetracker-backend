use db_adapters::user_adapter::Model as UserModel;
use domain_services::{
    reading_note_service::{
        ReadingNoteService, ReadingNoteServiceError, ReadingNoteServiceMutation, ReadingNoteUpdateWithTagsParams,
    },
    Db,
};
use thiserror::Error;
use uuid::Uuid;

use crate::journal::reading_notes::types::{ReadingNoteUpdateRequest, ReadingNoteVisible};

#[derive(Debug, Error)]
pub enum UpdateReadingNoteError {
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ReadingNoteServiceError> for UpdateReadingNoteError {
    fn from(e: ReadingNoteServiceError) -> Self {
        match e {
            ReadingNoteServiceError::ReadingNoteNotFound() => Self::NotFound("ReadingNote not found.".to_string()),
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
        reading_note_id = reading_note_id.to_string(),
        params.title.len = params.title.len(),
        params.text.len = params.text.len(),
        params.date = params.date.to_string(),
        params.tag_ids.len = params.tag_ids.len(),
    ),
    skip_all
)]
pub async fn update_reading_note<'a>(
    user: UserModel,
    params: ReadingNoteUpdateRequest,
    reading_note_id: Uuid,
    db: &Db,
) -> Result<ReadingNoteVisible, UpdateReadingNoteError> {
    let reading_note_service = ReadingNoteService::init(db);
    let reading_note = reading_note_service
        .update_with_tags(ReadingNoteUpdateWithTagsParams {
            title: params.title.clone(),
            page_number: params.page_number,
            text: params.text.clone(),
            date: params.date,
            tag_ids: params.tag_ids,
            reading_note_id,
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
