use db_adapters::ambition_adapter::{AmbitionAdapter, AmbitionMutation, CreateAmbitionParams};
use db_adapters::user_adapter::Model as UserModel;

use crate::{
    my_way::ambitions::types::{AmbitionCreateRequest, AmbitionVisible},
    UseCaseError,
};

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        params.name.len = params.name.len(),
        params.description.is_some = params.description.is_some(),
    ),
    skip_all
)]
pub async fn create_ambition<'a>(
    user: UserModel,
    params: AmbitionCreateRequest,
    ambition_adapter: AmbitionAdapter<'a>,
) -> Result<AmbitionVisible, UseCaseError> {
    ambition_adapter
        .create_with_tag(CreateAmbitionParams {
            name: params.name.clone(),
            description: params.description.clone(),
            user_id: user.id,
        })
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
