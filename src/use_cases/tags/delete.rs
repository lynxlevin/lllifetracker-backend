use db_adapters::{
    tag_adapter::{TagAdapter, TagFilter, TagMutation, TagQuery, TagType},
    user_adapter::Model as UserModel,
};
use uuid::Uuid;

use crate::UseCaseError;

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        tag_id = tag_id.to_string(),
    ),
    skip_all
)]
pub async fn delete_plain_tag<'a>(
    user: UserModel,
    tag_id: Uuid,
    tag_adapter: TagAdapter<'a>,
) -> Result<(), UseCaseError> {
    let tag = match tag_adapter
        .clone()
        .filter_eq_user(&user)
        .get_by_id(tag_id)
        .await
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))?
    {
        Some(tag) => tag,
        None => return Ok(()),
    };

    if tag.r#type != TagType::Plain {
        return Err(UseCaseError::BadRequest(
            "Tag to delete must be a plain tag.".to_string(),
        ));
    };
    tag_adapter
        .delete(tag)
        .await
        .map(|_| ())
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))
}
