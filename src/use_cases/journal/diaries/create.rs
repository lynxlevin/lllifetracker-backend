use domain_services::{
    diary_service::{DiaryCreateWithTagsParams, DiaryService, DiaryServiceError, DiaryServiceMutation},
    Db,
};
use entities::user as user_entity;
use thiserror::Error;

use crate::journal::diaries::types::{DiaryCreateRequest, DiaryVisible};

#[derive(Debug, Error)]
pub enum CreateDiaryError {
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DiaryServiceError> for CreateDiaryError {
    fn from(e: DiaryServiceError) -> Self {
        match e {
            DiaryServiceError::InvalidTagId() => Self::ValidationError("Invalid tag_id requested".to_string()),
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
pub async fn create_diary<'a>(
    user: user_entity::Model,
    params: DiaryCreateRequest,
    db: &Db,
) -> Result<DiaryVisible, CreateDiaryError> {
    let diary_service = DiaryService::init(db);
    let diary = diary_service
        .create_with_tags(DiaryCreateWithTagsParams {
            text: params.text.clone(),
            date: params.date,
            tag_ids: params.tag_ids,
            user_id: user.id,
        })
        .await?;

    Ok(DiaryVisible { id: diary.id, text: diary.text, date: diary.date })
}
