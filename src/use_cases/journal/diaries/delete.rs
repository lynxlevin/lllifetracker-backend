use domain_services::diary_service::{DiaryService, DiaryServiceError, DiaryServiceMutation};
use entities::user as user_entity;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum DeleteDiaryError {
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DiaryServiceError> for DeleteDiaryError {
    fn from(e: DiaryServiceError) -> Self {
        match e {
            DiaryServiceError::DiaryNotFound() => Self::NotFound("Diary not found.".to_string()),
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
pub async fn delete_diary<'a>(
    user: user_entity::Model,
    diary_id: Uuid,
    diary_service: DiaryService<'a>,
) -> Result<(), DeleteDiaryError> {
    diary_service.delete(diary_id, user.id).await?;
    Ok(())
}
