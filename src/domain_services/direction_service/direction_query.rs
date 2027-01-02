use std::future::Future;

use entities::{
    direction::{Column, Entity, Model, Relation},
    direction_category,
};
use sea_orm::{
    sea_query::NullOrdering, ColumnTrait, EntityTrait, JoinType::LeftJoin, Order::Asc, QueryFilter, QueryOrder,
    QuerySelect, RelationTrait,
};
use uuid::Uuid;

use crate::direction_service::{DirectionService, DirectionServiceError};

pub trait DirectionServiceQuery {
    fn list(&self, user_id: Uuid) -> impl Future<Output = Result<Vec<Model>, DirectionServiceError>>;
}

impl DirectionServiceQuery for DirectionService<'_> {
    async fn list(&self, user_id: Uuid) -> Result<Vec<Model>, DirectionServiceError> {
        let directions = Entity::find()
            .join(LeftJoin, Relation::DirectionCategory.def())
            .filter(Column::UserId.eq(user_id))
            .order_by_with_nulls(direction_category::Column::Ordering, Asc, NullOrdering::Last)
            .order_by_with_nulls(Column::Ordering, Asc, NullOrdering::First)
            .order_by(Column::CreatedAt, Asc)
            .all(self.db)
            .await?;

        Ok(directions)
    }
}
