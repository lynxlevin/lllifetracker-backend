use db_adapters::direction_adapter::{DirectionAdapter, DirectionFilter, DirectionMutation, DirectionQuery};
use db_adapters::user_adapter::Model as UserModel;
use uuid::Uuid;

use crate::{my_way::directions::types::DirectionVisible, UseCaseError};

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
    direction_adapter: DirectionAdapter<'a>,
) -> Result<DirectionVisible, UseCaseError> {
    let direction = direction_adapter
        .clone()
        .filter_eq_user(&user)
        .get_by_id(direction_id)
        .await
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))?
        .ok_or(UseCaseError::NotFound(
            "Direction with this id was not found".to_string(),
        ))?;

    direction_adapter
        .unarchive(direction)
        .await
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
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))
}
