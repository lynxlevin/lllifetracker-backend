use std::future::Future;

use chrono::NaiveDate;
use entities::{
    diaries_tags,
    diary::{ActiveModel, Column, Entity, Model},
    tag,
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DbErr, EntityTrait, IntoActiveModel, QueryFilter,
    QuerySelect, RuntimeErr::SqlxError,
};
use uuid::Uuid;

use crate::diary_service::{DiaryService, DiaryServiceError};

#[derive(Debug, Clone)]
pub struct DiaryCreateWithTagsParams {
    pub text: Option<String>,
    pub date: NaiveDate,
    pub tag_ids: Vec<Uuid>,
    pub user_id: Uuid,
}
#[derive(Debug, Clone)]
pub struct DiaryUpdateWithTagsParams {
    pub text: Option<String>,
    pub date: NaiveDate,
    pub tag_ids: Vec<Uuid>,
    pub diary_id: Uuid,
    pub user_id: Uuid,
}

pub trait DiaryServiceMutation {
    fn create_with_tags(
        &self,
        params: DiaryCreateWithTagsParams,
    ) -> impl Future<Output = Result<Model, DiaryServiceError>>;
    fn update_with_tags(
        &self,
        params: DiaryUpdateWithTagsParams,
    ) -> impl Future<Output = Result<Model, DiaryServiceError>>;
    fn delete(&self, diary_id: Uuid, user_id: Uuid) -> impl Future<Output = Result<(), DiaryServiceError>>;
}

impl DiaryServiceMutation for DiaryService<'_> {
    async fn create_with_tags(&self, params: DiaryCreateWithTagsParams) -> Result<Model, DiaryServiceError> {
        let diary = self
            .db
            .transaction_async(async |txn| {
                let diary = ActiveModel {
                    user_id: Set(params.user_id),
                    text: Set(params.text),
                    date: Set(params.date),
                    ..Default::default()
                }
                .insert(txn)
                .await?;

                let requested_tag_ids: Vec<Uuid> = tag::Entity::find()
                    .select_only()
                    .columns([tag::Column::Id])
                    .filter(tag::Column::UserId.eq(params.user_id))
                    .filter(tag::Column::Id.is_in(params.tag_ids))
                    .into_tuple()
                    .all(txn)
                    .await?;

                let tag_links = requested_tag_ids
                    .into_iter()
                    .map(|tag_id| diaries_tags::ActiveModel { diary_id: Set(diary.id), tag_id: Set(tag_id) });

                diaries_tags::Entity::insert_many(tag_links)
                    .exec(txn)
                    .await
                    .map_err(map_diaries_tags_db_error)?;

                Ok(diary)
            })
            .await?;

        Ok(diary)
    }

    async fn update_with_tags(&self, params: DiaryUpdateWithTagsParams) -> Result<Model, DiaryServiceError> {
        let diary = self
            .db
            .transaction_async(async |txn| {
                let diary = Entity::load()
                    .with(tag::Entity)
                    .filter(Column::Id.eq(params.diary_id))
                    .filter(Column::UserId.eq(params.user_id))
                    .one(txn)
                    .await?
                    .ok_or(DiaryServiceError::DiaryNotFound())?;

                let diary = diary
                    .into_active_model()
                    .set_text(params.text)
                    .set_date(params.date)
                    .update(txn)
                    .await?;

                let linked_tag_ids = diary.tags.clone().into_iter().map(|tag| tag.id).collect::<Vec<_>>();
                let requested_tag_ids: Vec<Uuid> = tag::Entity::find()
                    .select_only()
                    .columns([tag::Column::Id])
                    .filter(tag::Column::UserId.eq(params.user_id))
                    .filter(tag::Column::Id.is_in(params.tag_ids))
                    .into_tuple()
                    .all(txn)
                    .await?;
                let tag_ids_to_link = requested_tag_ids.iter().filter(|id| !linked_tag_ids.contains(id));
                let tag_ids_to_delete = linked_tag_ids
                    .iter()
                    .filter(|linked_tag_id| !requested_tag_ids.contains(linked_tag_id))
                    .map(|id| *id);

                let tag_links_to_create = tag_ids_to_link
                    .into_iter()
                    .map(|tag_id| diaries_tags::ActiveModel { diary_id: Set(diary.id), tag_id: Set(*tag_id) });
                diaries_tags::Entity::insert_many(tag_links_to_create)
                    .exec(txn)
                    .await
                    .map_err(map_diaries_tags_db_error)?;

                diaries_tags::Entity::delete_many()
                    .filter(diaries_tags::Column::DiaryId.eq(diary.id))
                    .filter(diaries_tags::Column::TagId.is_in(tag_ids_to_delete))
                    .exec(txn)
                    .await?;

                Ok(diary.into())
            })
            .await?;

        Ok(diary)
    }

    async fn delete(&self, diary_id: Uuid, user_id: Uuid) -> Result<(), DiaryServiceError> {
        Entity::delete_by_id(diary_id)
            .filter(Column::UserId.eq(user_id))
            .exec(self.db)
            .await?;

        Ok(())
    }
}

fn map_diaries_tags_db_error(e: DbErr) -> DiaryServiceError {
    match &e {
        DbErr::Query(SqlxError(err)) => match err.as_database_error() {
            Some(db_err) => match db_err.constraint() {
                // This should not happen, but just in case.
                Some("fk-diaries_tags-tag_id") => DiaryServiceError::InvalidTagId(),
                _ => e.into(),
            },
            None => e.into(),
        },
        _ => e.into(),
    }
}
