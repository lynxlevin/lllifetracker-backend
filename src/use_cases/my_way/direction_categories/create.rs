use crate::{
    my_way::direction_categories::types::{DirectionCategoryCreateRequest, DirectionCategoryVisible},
    UseCaseError,
};
use db_adapters::direction_category_adapter::{
    CreateDirectionCategoryParams, DirectionCategoryAdapter, DirectionCategoryFilter, DirectionCategoryMutation,
    DirectionCategoryQuery,
};
use db_adapters::user_adapter::Model as UserModel;

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        params.name.len = params.name.len(),
    ),
    skip_all
)]
pub async fn create_direction_category<'a>(
    user: UserModel,
    params: DirectionCategoryCreateRequest,
    category_adapter: DirectionCategoryAdapter<'a>,
) -> Result<DirectionCategoryVisible, UseCaseError> {
    let category_count = category_adapter
        .clone()
        .filter_eq_user(&user)
        .get_count()
        .await
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))?;

    category_adapter
        .create(CreateDirectionCategoryParams {
            name: params.name.clone(),
            ordering: Some(
                (category_count + 1)
                    .try_into()
                    .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))?,
            ),
            user_id: user.id,
        })
        .await
        .map(|category| DirectionCategoryVisible { id: category.id, name: category.name })
        .map_err(|e| UseCaseError::InternalServerError(format!("{:?}", e)))
}
