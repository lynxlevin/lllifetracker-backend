use db_adapters::user_adapter::Model as UserModel;
use domain_services::{
    direction_service::{
        DirectionService, DirectionServiceError, DirectionServiceMutation, DirectionUnarchiveParams,
    },
    Db,
};
use thiserror::Error;
use uuid::Uuid;

use crate::my_way::directions::types::DirectionVisible;

#[derive(Debug, Error)]
pub enum UnarchiveDirectionError {
    #[error("{0}")]
    NotFoundError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DirectionServiceError> for UnarchiveDirectionError {
    fn from(e: DirectionServiceError) -> Self {
        match e {
            DirectionServiceError::DirectionNotFound() => Self::NotFoundError(e.to_string()),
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
pub async fn unarchive_direction<'a>(
    user: UserModel,
    direction_id: Uuid,
    db: &Db,
) -> Result<DirectionVisible, UnarchiveDirectionError> {
    let direction_service = DirectionService::init(db);
    let direction = direction_service
        .unarchive(DirectionUnarchiveParams { user_id: user.id, direction_id })
        .await?;

    Ok(DirectionVisible {
        id: direction.id,
        name: direction.name,
        description: direction.description,
        category_id: direction.category_id,
        archived: direction.archived,
        display_type: direction.display_type,
        created_at: direction.created_at,
        updated_at: direction.updated_at,
    })
}
