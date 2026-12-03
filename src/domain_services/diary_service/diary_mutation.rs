use std::future::Future;

use chrono::NaiveDate;
use entities::{
    diaries_tags,
    diary::{ActiveModel, Model},
    tag,
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DbErr, EntityTrait, QueryFilter, QuerySelect,
    RuntimeErr::SqlxError,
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
pub trait DiaryServiceMutation {
    fn create_with_tags(
        &self,
        params: DiaryCreateWithTagsParams,
    ) -> impl Future<Output = Result<Model, DiaryServiceError>>;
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
                    .map_err(|e| match &e {
                        DbErr::Query(SqlxError(err)) => match err.as_database_error() {
                            Some(db_err) => match db_err.constraint() {
                                // This should not happen, but just in case.
                                Some("fk-diaries_tags-tag_id") => DiaryServiceError::InvalidTagId(),
                                _ => e.into(),
                            },
                            None => e.into(),
                        },
                        _ => e.into(),
                    })?;

                Ok(diary)
            })
            .await?;

        Ok(diary)
    }
}
