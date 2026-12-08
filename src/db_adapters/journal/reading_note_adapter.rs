use std::future::Future;

use common::db::Db;
use sea_orm::{
    ColumnTrait, DbConn, DbErr, DeriveColumn, EntityTrait, EnumIter, Order, QueryFilter, QueryOrder, QuerySelect,
    Select,
};

use entities::{
    reading_note::{Column, Entity},
    user,
};

#[derive(Clone)]
pub struct ReadingNoteAdapter<'a> {
    pub db: &'a DbConn,
    pub query: Select<Entity>,
}

impl<'a> ReadingNoteAdapter<'a> {
    pub fn init(db: &'a Db) -> Self {
        Self { db: &db.db, query: Entity::find() }
    }
}

pub trait ReadingNoteFilter {
    fn filter_eq_user(self, user: &user::Model) -> Self;
}

impl ReadingNoteFilter for ReadingNoteAdapter<'_> {
    fn filter_eq_user(mut self, user: &user::Model) -> Self {
        self.query = self.query.filter(Column::UserId.eq(user.id));
        self
    }
}

pub trait ReadingNoteOrder {
    fn order_by_title(self, order: Order) -> Self;
}

impl ReadingNoteOrder for ReadingNoteAdapter<'_> {
    fn order_by_title(mut self, order: Order) -> Self {
        self.query = self.query.order_by(Column::Title, order);
        self
    }
}

#[derive(EnumIter, DeriveColumn, Clone, Copy, Debug)]
enum TitleQuery {
    Title,
}

pub trait ReadingNoteQuery {
    fn get_all_only_titles(self) -> impl Future<Output = Result<Vec<String>, DbErr>>;
}

impl ReadingNoteQuery for ReadingNoteAdapter<'_> {
    async fn get_all_only_titles(self) -> Result<Vec<String>, DbErr> {
        self.query
            .select_only()
            .column(Column::Title)
            .distinct()
            .into_values::<String, TitleQuery>()
            .all(self.db)
            .await
    }
}
