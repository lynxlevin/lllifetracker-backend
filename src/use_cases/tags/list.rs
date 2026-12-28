use db_adapters::{
    tag_adapter::{TagAdapter, TagFilter, TagJoin, TagOrder, TagQuery},
    Order::Asc,
};
use db_adapters::user_adapter::Model as UserModel;

use crate::{tags::types::TagVisible, UseCaseError};

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
    ),
    skip_all
)]
pub async fn list_tags<'a>(
    user: UserModel,
    tag_adapter: TagAdapter<'a>,
) -> Result<Vec<TagVisible>, UseCaseError> {
    let mut tags = tag_adapter
        .join_ambition()
        .join_direction()
        .join_action()
        .filter_eq_user(&user)
        .order_by_ambition_ordering_nulls_first(Asc)
        .order_by_direction_ordering_nulls_first(Asc)
        .order_by_action_ordering_nulls_first(Asc)
        .order_by_created_at(Asc)
        .get_all_tags()
        .await
        .map(|tags| {
            tags.into_iter()
                .map(|tag| TagVisible {
                    id: tag.id,
                    name: tag.name,
                    r#type: tag.r#type,
                    created_at: tag.created_at,
                })
                .collect::<Vec<_>>()
        })
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))?;
    tags.sort_by_key(|tag| tag.r#type);
    Ok(tags)
}
