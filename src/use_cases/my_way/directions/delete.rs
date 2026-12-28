use db_adapters::direction_adapter::{DirectionAdapter, DirectionFilter, DirectionMutation, DirectionQuery};
use db_adapters::user_adapter::Model as UserModel;
use uuid::Uuid;

use crate::UseCaseError;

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
    direction_adapter: DirectionAdapter<'a>,
) -> Result<(), UseCaseError> {
    let direction = match direction_adapter
        .clone()
        .filter_eq_user(&user)
        .get_by_id(direction_id)
        .await
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))?
    {
        Some(direction) => direction,
        None => return Ok(()),
    };
    direction_adapter
        .delete(direction)
        .await
        .map(|_| ())
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))
}
