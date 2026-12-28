use uuid::Uuid;

use crate::{my_way::ambitions::types::AmbitionVisible, UseCaseError};
use db_adapters::ambition_adapter::{AmbitionAdapter, AmbitionFilter, AmbitionMutation, AmbitionQuery};
use db_adapters::user_adapter::Model as UserModel;

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        ambition_id = ambition_id.to_string(),
    ),
    skip_all
)]
pub async fn unarchive_ambition<'a>(
    user: UserModel,
    ambition_id: Uuid,
    ambition_adapter: AmbitionAdapter<'a>,
) -> Result<AmbitionVisible, UseCaseError> {
    let ambition = ambition_adapter
        .clone()
        .filter_eq_user(&user)
        .get_by_id(ambition_id)
        .await
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))?
        .ok_or(UseCaseError::NotFound(
            "Ambition with this id was not found".to_string(),
        ))?;

    ambition_adapter
        .unarchive(ambition)
        .await
        .map(|ambition| AmbitionVisible {
            id: ambition.id,
            name: ambition.name,
            description: ambition.description,
            archived: ambition.archived,
            created_at: ambition.created_at,
            updated_at: ambition.updated_at,
        })
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))
}
