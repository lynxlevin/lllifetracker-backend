use uuid::Uuid;

use db_adapters::direction_category_adapter::{
    DirectionCategoryAdapter, DirectionCategoryFilter, DirectionCategoryMutation, DirectionCategoryQuery,
};
use db_adapters::user_adapter::Model as UserModel;

use crate::UseCaseError;

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        category_id = category_id.to_string(),
    ),
    skip_all
)]
pub async fn delete_direction_category<'a>(
    user: UserModel,
    category_id: Uuid,
    category_adapter: DirectionCategoryAdapter<'a>,
) -> Result<(), UseCaseError> {
    let category = match category_adapter
        .clone()
        .filter_eq_user(&user)
        .get_by_id(category_id)
        .await
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))?
    {
        Some(category) => category,
        None => return Ok(()),
    };

    category_adapter
        .delete(category)
        .await
        .map(|_| ())
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))
}
