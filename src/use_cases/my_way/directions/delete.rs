use db_adapters::user_adapter::Model as UserModel;
use domain_services::direction_service::{
    DirectionDeleteParams, DirectionService, DirectionServiceError, DirectionServiceMutation,
};
use domain_services::Db;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum DeleteDirectionError {
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DirectionServiceError> for DeleteDirectionError {
    fn from(e: DirectionServiceError) -> Self {
        match e {
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        direction_id = direction_id.to_string(),
    ),
    skip_all
)]
pub async fn delete_direction<'a>(
    user: UserModel,
    direction_id: Uuid,
    db: &Db,
) -> Result<(), DeleteDirectionError> {
    let direction_service = DirectionService::init(db);
    match direction_service
        .delete(DirectionDeleteParams { user_id: user.id, direction_id })
        .await
    {
        Ok(_) => Ok(()),
        Err(e) => match e {
            DirectionServiceError::DirectionNotFound() => Ok(()),
            _ => Err(e.into()),
        },
    }
}
