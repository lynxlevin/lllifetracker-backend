use std::future::Future;

use entities::action::{Column, Entity, Model};
use sea_orm::{sea_query::NullOrdering, ColumnTrait, EntityTrait, Order, QueryFilter, QueryOrder};
use uuid::Uuid;

use crate::action_service::{ActionService, ActionServiceError};

pub trait ActionServiceQuery {
    fn list(&self, user_id: Uuid) -> impl Future<Output = Result<Vec<Model>, ActionServiceError>>;
}

impl ActionServiceQuery for ActionService<'_> {
    async fn list(&self, user_id: Uuid) -> Result<Vec<Model>, ActionServiceError> {
        let actions = Entity::find()
            .filter(Column::UserId.eq(user_id))
            .order_by_with_nulls(Column::Ordering, Order::Asc, NullOrdering::Last)
            .order_by_asc(Column::CreatedAt)
            .all(self.db)
            .await?;

        Ok(actions)
    }
}
