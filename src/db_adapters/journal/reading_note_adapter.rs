use std::future::Future;

use chrono::{NaiveDate, Utc};
use common::db::Db;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DbConn, DbErr, DeriveColumn, EntityTrait, EnumIter, IntoActiveModel,
    JoinType::LeftJoin, ModelTrait, Order, QueryFilter, QueryOrder, QuerySelect, RelationTrait,
    RuntimeErr::SqlxError, Select, Set,
};
use uuid::Uuid;

use entities::{
    reading_note::{ActiveModel, Column, Entity, Model},
    reading_notes_tags, tag, user,
};

use crate::CustomDbErr;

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

pub trait ReadingNoteJoin {
    fn join_tags(self) -> Self;
}

impl ReadingNoteJoin for ReadingNoteAdapter<'_> {
    fn join_tags(mut self) -> Self {
        self.query = self
            .query
            .join_rev(LeftJoin, reading_notes_tags::Relation::ReadingNote.def())
            .join(LeftJoin, reading_notes_tags::Relation::Tag.def());
        self
    }
}

pub trait ReadingNoteFilter {
    fn filter_eq_id(self, id: Uuid) -> Self;
    fn filter_eq_user(self, user: &user::Model) -> Self;
}

impl ReadingNoteFilter for ReadingNoteAdapter<'_> {
    fn filter_eq_id(mut self, id: Uuid) -> Self {
        self.query = self.query.filter(Column::Id.eq(id));
        self
    }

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
    fn get_by_id(self, id: Uuid) -> impl Future<Output = Result<Option<Model>, DbErr>>;
    fn get_with_tags(self) -> impl Future<Output = Result<Option<(Model, Vec<tag::Model>)>, DbErr>>;
    fn get_all_only_titles(self) -> impl Future<Output = Result<Vec<String>, DbErr>>;
}

impl ReadingNoteQuery for ReadingNoteAdapter<'_> {
    async fn get_by_id(self, id: Uuid) -> Result<Option<Model>, DbErr> {
        self.query.filter(Column::Id.eq(id)).one(self.db).await
    }

    async fn get_with_tags(self) -> Result<Option<(Model, Vec<tag::Model>)>, DbErr> {
        match self.query.select_with(tag::Entity).all(self.db).await {
            Ok(reading_notes) => match reading_notes.len() > 0 {
                true => Ok(reading_notes.into_iter().nth(0)),
                false => Ok(None),
            },
            Err(e) => Err(e),
        }
    }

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

#[derive(Debug, Clone)]
pub struct CreateReadingNoteParams {
    pub title: String,
    pub page_number: i16,
    pub text: String,
    pub date: NaiveDate,
    pub user_id: Uuid,
}

#[derive(Debug, Clone)]
pub struct UpdateReadingNoteParams {
    pub title: String,
    pub page_number: i16,
    pub text: String,
    pub date: NaiveDate,
}

pub trait ReadingNoteMutation {
    fn create(self, params: CreateReadingNoteParams) -> impl Future<Output = Result<Model, DbErr>>;
    fn update(
        self,
        reading_note: Model,
        params: UpdateReadingNoteParams,
    ) -> impl Future<Output = Result<Model, DbErr>>;
    fn delete(self, reading_note: Model) -> impl Future<Output = Result<(), DbErr>>;
    fn link_tags(
        &self,
        reading_note: &Model,
        tag_ids: impl IntoIterator<Item = Uuid>,
    ) -> impl Future<Output = Result<(), DbErr>>;
    fn unlink_tags(
        &self,
        reading_note: &Model,
        tag_ids: impl IntoIterator<Item = Uuid>,
    ) -> impl Future<Output = Result<(), DbErr>>;
}

impl ReadingNoteMutation for ReadingNoteAdapter<'_> {
    async fn create(self, params: CreateReadingNoteParams) -> Result<Model, DbErr> {
        let now = Utc::now();
        ActiveModel {
            id: Set(Uuid::now_v7()),
            user_id: Set(params.user_id),
            title: Set(params.title.to_owned()),
            page_number: Set(params.page_number),
            text: Set(params.text.to_owned()),
            date: Set(params.date),
            created_at: Set(now.into()),
            updated_at: Set(now.into()),
        }
        .insert(self.db)
        .await
    }

    async fn update(self, reading_note: Model, params: UpdateReadingNoteParams) -> Result<Model, DbErr> {
        let mut reading_note = reading_note.into_active_model();
        reading_note.title = Set(params.title);
        reading_note.page_number = Set(params.page_number);
        reading_note.text = Set(params.text);
        reading_note.date = Set(params.date);
        reading_note.updated_at = Set(Utc::now().into());
        reading_note.update(self.db).await
    }

    async fn delete(self, reading_note: Model) -> Result<(), DbErr> {
        reading_note.delete(self.db).await.map(|_| ())
    }

    async fn link_tags(&self, reading_note: &Model, tag_ids: impl IntoIterator<Item = Uuid>) -> Result<(), DbErr> {
        let tag_links = tag_ids.into_iter().map(|tag_id| reading_notes_tags::ActiveModel {
            reading_note_id: Set(reading_note.id),
            tag_id: Set(tag_id),
        });
        reading_notes_tags::Entity::insert_many(tag_links)
            .exec(self.db)
            .await
            .map(|_| ())
            .map_err(|e| match &e {
                DbErr::Query(SqlxError(err)) => match err.as_database_error() {
                    Some(db_err) => match db_err.constraint() {
                        Some("fk-book_excerpts_tags-tag_id") => DbErr::Custom(CustomDbErr::NotFound.to_string()),
                        Some("fk-reading_notes_tags-tag_id") => DbErr::Custom(CustomDbErr::NotFound.to_string()),
                        _ => e,
                    },
                    None => e,
                },
                _ => e,
            })
    }

    async fn unlink_tags(
        &self,
        reading_note: &Model,
        tag_ids: impl IntoIterator<Item = Uuid>,
    ) -> Result<(), DbErr> {
        reading_notes_tags::Entity::delete_many()
            .filter(reading_notes_tags::Column::ReadingNoteId.eq(reading_note.id))
            .filter(reading_notes_tags::Column::TagId.is_in(tag_ids))
            .exec(self.db)
            .await
            .map(|_| ())
    }
}
