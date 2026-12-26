use uuid::Uuid;

use crate::{
    my_way::ambitions::types::{AmbitionUpdateRequest, AmbitionVisible},
    UseCaseError,
};
use db_adapters::ambition_adapter::{
    AmbitionAdapter, AmbitionFilter, AmbitionMutation, AmbitionQuery, UpdateAmbitionParams,
};
use db_adapters::user_adapter::Model as UserModel;

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        ambition_id = ambition_id.to_string(),
        params.name.len = params.name.len(),
        params.description.is_some = params.description.is_some(),
    ),
    skip_all
)]
pub async fn update_ambition<'a>(
    user: UserModel,
    params: AmbitionUpdateRequest,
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
        .update(
            ambition,
            UpdateAmbitionParams { name: params.name.clone(), description: params.description.clone() },
        )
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
