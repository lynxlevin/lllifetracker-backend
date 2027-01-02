use db_adapters::user_adapter::Model as UserModel;
use domain_services::direction_service::{DirectionService, DirectionServiceError, DirectionServiceQuery};
use domain_services::Db;
use thiserror::Error;

use crate::my_way::directions::types::DirectionVisible;

#[derive(Debug, Error)]
pub enum ListDirectionsError {
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DirectionServiceError> for ListDirectionsError {
    fn from(e: DirectionServiceError) -> Self {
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
pub async fn list_directions<'a>(user: UserModel, db: &Db) -> Result<Vec<DirectionVisible>, ListDirectionsError> {
    let direction_service = DirectionService::init(db);
    let directions = direction_service.list(user.id).await?;

    Ok(directions
        .into_iter()
        .map(|direction| DirectionVisible {
            id: direction.id,
            name: direction.name,
            description: direction.description,
            category_id: direction.category_id,
            archived: direction.archived,
            display_type: direction.display_type,
            created_at: direction.created_at,
            updated_at: direction.updated_at,
        })
        .collect())
}
