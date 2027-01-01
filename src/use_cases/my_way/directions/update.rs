use db_adapters::user_adapter::Model as UserModel;
use db_adapters::{
    direction_adapter::{
        DirectionAdapter, DirectionFilter, DirectionMutation, DirectionQuery, UpdateDirectionParams,
    },
    direction_category_adapter::{DirectionCategoryAdapter, DirectionCategoryFilter, DirectionCategoryQuery},
};
use uuid::Uuid;

use crate::{
    my_way::directions::types::{DirectionUpdateRequest, DirectionVisible},
    UseCaseError,
};

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        direction_id = direction_id.to_string(),
        params.name.len = params.name.len(),
        params.description.is_some = params.description.is_some(),
        params.category_id.is_some = params.category_id.is_some(),
    ),
    skip_all
)]
pub async fn update_direction<'a>(
    user: UserModel,
    params: DirectionUpdateRequest,
    direction_id: Uuid,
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
        .update(
            direction,
            UpdateDirectionParams {
                name: params.name.clone(),
                description: params.description.clone(),
                category_id,
            },
        )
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
