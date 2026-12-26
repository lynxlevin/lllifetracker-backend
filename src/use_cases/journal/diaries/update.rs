use domain_services::{
    diary_service::{DiaryService, DiaryServiceError, DiaryServiceMutation, DiaryUpdateWithTagsParams},
    Db,
};
use db_adapters::user_adapter::Model as UserModel;
use thiserror::Error;
use uuid::Uuid;

use crate::journal::diaries::types::{DiaryUpdateRequest, DiaryVisible};

#[derive(Debug, Error)]
pub enum UpdateDiaryError {
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DiaryServiceError> for UpdateDiaryError {
    fn from(e: DiaryServiceError) -> Self {
        match e {
            DiaryServiceError::DiaryNotFound() => Self::NotFound("Diary not found.".to_string()),
            DiaryServiceError::InvalidTagId() => Self::ValidationError("Invalid tag_id requested".to_string()),
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        diary_id = diary_id.to_string(),
    ),
    skip_all
)]
pub async fn update_diary<'a>(
    user: UserModel,
    params: DiaryUpdateRequest,
    diary_id: Uuid,
    db: &Db,
) -> Result<DiaryVisible, UpdateDiaryError> {
    let diary_service = DiaryService::init(db);
    let diary = diary_service
        .update_with_tags(DiaryUpdateWithTagsParams {
            text: params.text,
            date: params.date,
            tag_ids: params.tag_ids,
            diary_id,
            user_id: user.id,
        })
        .await?;

    Ok(DiaryVisible { id: diary.id, text: diary.text, date: diary.date })
}
