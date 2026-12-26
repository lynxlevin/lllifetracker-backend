use uuid::Uuid;

use crate::UseCaseError;
use db_adapters::ambition_adapter::{AmbitionAdapter, AmbitionFilter, AmbitionMutation, AmbitionQuery};
use db_adapters::user_adapter::Model as UserModel;

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        ambition_id = ambition_id.to_string(),
    ),
    skip_all
)]
pub async fn delete_ambition<'a>(
    user: UserModel,
    ambition_id: Uuid,
    ambition_adapter: AmbitionAdapter<'a>,
) -> Result<(), UseCaseError> {
    let ambition = match ambition_adapter
        .clone()
        .filter_eq_user(&user)
        .get_by_id(ambition_id)
        .await
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))?
    {
        Some(ambition) => ambition,
        None => return Ok(()),
    };
    ambition_adapter
        .delete(ambition)
        .await
        .map(|_| ())
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))
}
