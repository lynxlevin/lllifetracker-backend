use std::future::Future;

use common::db::Db;
use sea_orm::{
    sea_query::NullOrdering::{First, Last},
    ColumnTrait, DbConn, DbErr, EntityTrait,
    JoinType::LeftJoin,
    Order, QueryFilter, QueryOrder, QuerySelect, RelationTrait, Select,
};

use entities::{
    direction::{Column, Entity, Model, Relation},
    direction_category, user,
};

#[derive(Clone)]
pub struct DirectionAdapter<'a> {
    pub db: &'a DbConn,
    pub query: Select<Entity>,
}

impl<'a> DirectionAdapter<'a> {
    pub fn init(db: &'a Db) -> Self {
        Self { db: &db.db, query: Entity::find() }
    }
}

pub trait DirectionJoin {
    fn join_category(self) -> Self;
}

impl DirectionJoin for DirectionAdapter<'_> {
    fn join_category(mut self) -> Self {
        self.query = self.query.join(LeftJoin, Relation::DirectionCategory.def());
        self
    }
}

pub trait DirectionFilter {
    fn filter_eq_user(self, user: &user::Model) -> Self;
}

impl DirectionFilter for DirectionAdapter<'_> {
    fn filter_eq_user(mut self, user: &user::Model) -> Self {
        self.query = self.query.filter(Column::UserId.eq(user.id));
        self
    }
}

pub trait DirectionOrder {
    fn order_by_category_ordering_nulls_last(self, order: Order) -> Self;
    fn order_by_ordering_nulls_first(self, order: Order) -> Self;
    fn order_by_created_at(self, order: Order) -> Self;
}

impl DirectionOrder for DirectionAdapter<'_> {
    fn order_by_category_ordering_nulls_last(mut self, order: Order) -> Self {
        self.query = self
            .query
            .order_by_with_nulls(direction_category::Column::Ordering, order, Last);
        self
    }

    fn order_by_ordering_nulls_first(mut self, order: Order) -> Self {
        self.query = self.query.order_by_with_nulls(Column::Ordering, order, First);
        self
    }

    fn order_by_created_at(mut self, order: Order) -> Self {
        self.query = self.query.order_by(Column::CreatedAt, order);
        self
    }
}

pub trait DirectionQuery {
    fn get_all(self) -> impl Future<Output = Result<Vec<Model>, DbErr>>;
}

impl DirectionQuery for DirectionAdapter<'_> {
    async fn get_all(self) -> Result<Vec<Model>, DbErr> {
        self.query.all(self.db).await
    }
}
