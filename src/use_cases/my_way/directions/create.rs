use db_adapters::user_adapter::Model as UserModel;
use db_adapters::{
    direction_adapter::{CreateDirectionParams, DirectionAdapter, DirectionMutation},
    direction_category_adapter::{DirectionCategoryAdapter, DirectionCategoryFilter, DirectionCategoryQuery},
};

use crate::{
    my_way::directions::types::{DirectionCreateRequest, DirectionVisible},
    UseCaseError,
};

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        params.name.len = params.name.len(),
        params.description.is_some = params.description.is_some(),
        params.category_id.is_some = params.category_id.is_some(),
    ),
    skip_all
)]
pub async fn create_direction<'a>(
    user: UserModel,
    params: DirectionCreateRequest,
    direction_adapter: DirectionAdapter<'a>,
    category_adapter: DirectionCategoryAdapter<'a>,
) -> Result<DirectionVisible, UseCaseError> {
    let category_id = match params.category_id {
        Some(category_id) => category_adapter
            .filter_eq_user(&user)
            .get_by_id(category_id)
            .await
            .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))?
            .and(Some(category_id)),
        None => None,
    };
    direction_adapter
        .create_with_tag(CreateDirectionParams {
            name: params.name.clone(),
            description: params.description.clone(),
            category_id,
            user_id: user.id,
        })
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
