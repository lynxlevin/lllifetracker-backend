use db_adapters::user_adapter::Model as UserModel;
use db_adapters::{
    direction_adapter::{DirectionAdapter, DirectionFilter, DirectionJoin, DirectionOrder, DirectionQuery},
    Order::Asc,
};

use crate::{my_way::directions::types::DirectionVisible, UseCaseError};

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
    ),
    skip_all
)]
pub async fn list_directions<'a>(
    user: UserModel,
    direction_adapter: DirectionAdapter<'a>,
) -> Result<Vec<DirectionVisible>, UseCaseError> {
    match direction_adapter
        .join_category()
        .filter_eq_user(&user)
        .order_by_category_ordering_nulls_last(Asc)
        .order_by_ordering_nulls_first(Asc)
        .order_by_created_at(Asc)
        .get_all()
        .await
    {
        Ok(directions) => Ok(directions
            .into_iter()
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
            .collect::<Vec<_>>()),
        Err(e) => Err(UseCaseError::InternalServerError(format!("{:?}", e))),
    }
}
