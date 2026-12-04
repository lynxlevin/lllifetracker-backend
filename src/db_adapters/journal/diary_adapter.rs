use std::future::Future;

use chrono::{DateTime, FixedOffset, NaiveDate};
use common::db::Db;
use sea_orm::{
    prelude::Expr, sea_query::NullOrdering::Last, ColumnAsExpr, ColumnTrait, DbConn, DbErr, EntityTrait,
    ExprTrait, FromQueryResult, JoinType::LeftJoin, ModelTrait, Order, QueryFilter, QueryOrder, QuerySelect,
    RelationTrait, Select,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use entities::{
    action, ambition, diaries_tags,
    diary::{Column, Entity, Model},
    direction,
    tag::{self, TagType},
    user,
};

use crate::tag_adapter::TagWithName;

#[derive(Clone)]
pub struct DiaryAdapter<'a> {
    pub db: &'a DbConn,
    pub query: Select<Entity>,
}

impl<'a> DiaryAdapter<'a> {
    pub fn init(db: &'a Db) -> Self {
        Self { db: &db.db, query: Entity::find() }
    }
}

pub trait DiaryJoin {
    fn join_tags(self) -> Self;
    fn join_my_way_via_tags(self) -> Self;
}

impl DiaryJoin for DiaryAdapter<'_> {
    fn join_tags(mut self) -> Self {
        self.query = self
            .query
            .join_rev(LeftJoin, diaries_tags::Relation::Diary.def())
            .join(LeftJoin, diaries_tags::Relation::Tag.def());
        self
    }
    fn join_my_way_via_tags(mut self) -> Self {
        self.query = self
            .query
            .join(LeftJoin, tag::Relation::Ambition.def())
            .join(LeftJoin, tag::Relation::Direction.def())
            .join(LeftJoin, tag::Relation::Action.def());
        self
    }
}

pub trait DiaryFilter {
    fn filter_eq_user(self, user: &user::Model) -> Self;
}

impl DiaryFilter for DiaryAdapter<'_> {
    fn filter_eq_user(mut self, user: &user::Model) -> Self {
        self.query = self.query.filter(Column::UserId.eq(user.id));
        self
    }
}

pub trait DiaryOrder {
    fn order_by_date(self, order: Order) -> Self;
    fn order_by_id(self, order: Order) -> Self;
    fn order_by_ambition_created_at_nulls_last(self, order: Order) -> Self;
    fn order_by_direction_created_at_nulls_last(self, order: Order) -> Self;
    fn order_by_action_created_at_nulls_last(self, order: Order) -> Self;
    fn order_by_tag_created_at_nulls_last(self, order: Order) -> Self;
}

impl DiaryOrder for DiaryAdapter<'_> {
    fn order_by_date(mut self, order: Order) -> Self {
        self.query = self.query.order_by(Column::Date, order);
        self
    }

    fn order_by_id(mut self, order: Order) -> Self {
        // NOTE: Using Id in place of created_at timestamp because diary does not have timestamps.
        self.query = self.query.order_by(Column::Id, order);
        self
    }

    fn order_by_ambition_created_at_nulls_last(mut self, order: Order) -> Self {
        self.query = self.query.order_by_with_nulls(ambition::Column::CreatedAt, order, Last);
        self
    }

    fn order_by_direction_created_at_nulls_last(mut self, order: Order) -> Self {
        self.query = self
            .query
            .order_by_with_nulls(direction::Column::CreatedAt, order, Last);
        self
    }

    fn order_by_action_created_at_nulls_last(mut self, order: Order) -> Self {
        self.query = self.query.order_by_with_nulls(action::Column::CreatedAt, order, Last);
        self
    }

    fn order_by_tag_created_at_nulls_last(mut self, order: Order) -> Self {
        self.query = self.query.order_by_with_nulls(tag::Column::CreatedAt, order, Last);
        self
    }
}

#[derive(FromQueryResult, Debug, Serialize, Deserialize, PartialEq)]
pub struct DiaryWithTag {
    pub id: Uuid,
    pub text: Option<String>,
    pub date: NaiveDate,
    pub tag_id: Option<Uuid>,
    pub tag_name: Option<String>,
    pub tag_type: Option<TagType>,
    pub tag_created_at: Option<DateTime<FixedOffset>>,
}

impl Into<TagWithName> for &DiaryWithTag {
    /// Unsafe: panics if tag_id, tag_name, tag_type, tag_created_at are None.
    fn into(self) -> TagWithName {
        TagWithName {
            id: self.tag_id.unwrap(),
            name: self.tag_name.clone().unwrap(),
            r#type: self.tag_type.clone().unwrap(),
            created_at: self.tag_created_at.unwrap(),
        }
    }
}

pub trait DiaryQuery {
    fn get_all_with_tags(self) -> impl Future<Output = Result<Vec<DiaryWithTag>, DbErr>>;
    fn get_by_id(self, id: Uuid) -> impl Future<Output = Result<Option<Model>, DbErr>>;
}

impl DiaryQuery for DiaryAdapter<'_> {
    async fn get_all_with_tags(self) -> Result<Vec<DiaryWithTag>, DbErr> {
        self.query
            .column_as(tag::Column::Id, "tag_id")
            .expr_as(
                Expr::case(
                    Expr::col(tag::Column::Type).cast_as("text").eq(TagType::Ambition),
                    ambition::Column::Name.into_column_as_expr(),
                )
                .case(
                    Expr::col(tag::Column::Type).cast_as("text").eq(TagType::Direction),
                    direction::Column::Name.into_column_as_expr(),
                )
                .case(
                    Expr::col(tag::Column::Type).cast_as("text").eq(TagType::Action),
                    action::Column::Name.into_column_as_expr(),
                )
                .case(
                    Expr::col(tag::Column::Type).cast_as("text").eq(TagType::Plain),
                    tag::Column::Name.into_column_as_expr(),
                )
                .finally("no_name"),
                "tag_name",
            )
            .column_as(tag::Column::Type, "tag_type")
            .column_as(tag::Column::CreatedAt, "tag_created_at")
            .into_model::<DiaryWithTag>()
            .all(self.db)
            .await
    }

    async fn get_by_id(self, id: Uuid) -> Result<Option<Model>, DbErr> {
        self.query.filter(Column::Id.eq(id)).one(self.db).await
    }
}

pub trait DiaryMutation {
    fn delete(self, diary: Model) -> impl Future<Output = Result<(), DbErr>>;
}

impl DiaryMutation for DiaryAdapter<'_> {
    async fn delete(self, diary: Model) -> Result<(), DbErr> {
        diary.delete(self.db).await.map(|_| ())
    }
}
