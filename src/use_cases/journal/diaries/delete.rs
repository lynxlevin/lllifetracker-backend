use domain_services::{
    diary_service::{DiaryService, DiaryServiceError, DiaryServiceMutation},
    Db,
};
use db_adapters::user_adapter::Model as UserModel;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum DeleteDiaryError {
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DiaryServiceError> for DeleteDiaryError {
    fn from(e: DiaryServiceError) -> Self {
        match e {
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
pub async fn delete_diary<'a>(user: UserModel, diary_id: Uuid, db: &Db) -> Result<(), DeleteDiaryError> {
    let diary_service = DiaryService::init(db);
    diary_service.delete(diary_id, user.id).await?;
    Ok(())
}
