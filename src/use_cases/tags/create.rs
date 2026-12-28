use db_adapters::{
    tag_adapter::{CreatePlainTagParams, TagAdapter, TagMutation, TagType},
    user_adapter::Model as UserModel,
};

use crate::{
    tags::types::{TagCreateRequest, TagVisible},
    UseCaseError,
};

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        params.name.len = params.name.len(),
    ),
    skip_all
)]
pub async fn create_plain_tag<'a>(
    user: UserModel,
    params: TagCreateRequest,
    tag_adapter: TagAdapter<'a>,
) -> Result<TagVisible, UseCaseError> {
    tag_adapter
        .create_plain(CreatePlainTagParams { name: params.name.clone(), user_id: user.id })
        .await
        .map(|tag| TagVisible {
            id: tag.id,
            name: tag.name.unwrap(),
            r#type: TagType::Plain,
            created_at: tag.created_at,
        })
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))
}
