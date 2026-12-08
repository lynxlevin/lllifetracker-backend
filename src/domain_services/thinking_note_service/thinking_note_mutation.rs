use std::future::Future;

use chrono::{NaiveDate, Utc};
use entities::{
    tag,
    thinking_note::{ActiveModel, Column, Entity, Model},
    thinking_note_tags,
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DbErr, EntityTrait, IntoActiveModel, QueryFilter,
    QuerySelect, RuntimeErr::SqlxError,
};
use uuid::Uuid;

use crate::thinking_note_service::{ThinkingNoteService, ThinkingNoteServiceError};

#[derive(Debug, Clone)]
pub struct ThinkingNoteCreateWithTagsParams {
    pub question: Option<String>,
    pub thought: Option<String>,
    pub answer: Option<String>,
    pub tag_ids: Vec<Uuid>,
    pub user_id: Uuid,
}
// #[derive(Debug, Clone)]
// pub struct ThinkingNoteUpdateWithTagsParams {
//     pub question: Option<String>,
//     pub thought: Option<String>,
//     pub answer: Option<String>,
//     pub tag_ids: Vec<Uuid>,
//     pub thinking_note_id: Uuid,
//     pub user_id: Uuid,
// }

pub trait ThinkingNoteServiceMutation {
    fn create_with_tags(
        &self,
        params: ThinkingNoteCreateWithTagsParams,
    ) -> impl Future<Output = Result<Model, ThinkingNoteServiceError>>;
    // fn update_with_tags(
    //     &self,
    //     params: ThinkingNoteUpdateWithTagsParams,
    // ) -> impl Future<Output = Result<Model, ThinkingNoteServiceError>>;
    // fn delete(
    //     &self,
    //     thinking_note_id: Uuid,
    //     user_id: Uuid,
    // ) -> impl Future<Output = Result<(), ThinkingNoteServiceError>>;
}

impl ThinkingNoteServiceMutation for ThinkingNoteService<'_> {
    async fn create_with_tags(
        &self,
        params: ThinkingNoteCreateWithTagsParams,
    ) -> Result<Model, ThinkingNoteServiceError> {
        let thinking_note = self
            .db
            .transaction_async(async |txn| {
                let thinking_note = ActiveModel {
                    user_id: Set(params.user_id),
                    question: Set(params.question),
                    thought: Set(params.thought),
                    answer: Set(params.answer),
                    resolved_at: Set(None),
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
                    .map(|tag_id| thinking_note_tags::ActiveModel {
                        thinking_note_id: Set(thinking_note.id),
                        tag_id: Set(tag_id),
                    });

                thinking_note_tags::Entity::insert_many(tag_links)
                    .exec(txn)
                    .await
                    .map_err(map_thinking_notes_tags_db_error)?;

                Ok(thinking_note)
            })
            .await?;

        Ok(thinking_note)
    }

    // async fn update_with_tags(
    //     &self,
    //     params: ThinkingNoteUpdateWithTagsParams,
    // ) -> Result<Model, ThinkingNoteServiceError> {
    //     let thinking_note = self
    //         .db
    //         .transaction_async(async |txn| {
    //             let thinking_note = Entity::load()
    //                 .with(tag::Entity)
    //                 .filter(Column::Id.eq(params.thinking_note_id))
    //                 .filter(Column::UserId.eq(params.user_id))
    //                 .one(txn)
    //                 .await?
    //                 .ok_or(ThinkingNoteServiceError::ThinkingNoteNotFound())?;

    //             let thinking_note = thinking_note
    //                 .into_active_model()
    //                 .set_title(params.title)
    //                 .set_page_number(params.page_number)
    //                 .set_text(params.text)
    //                 .set_date(params.date)
    //                 .set_updated_at(Utc::now())
    //                 .update(txn)
    //                 .await?;

    //             let linked_tag_ids = thinking_note
    //                 .tags
    //                 .clone()
    //                 .into_iter()
    //                 .map(|tag| tag.id)
    //                 .collect::<Vec<_>>();
    //             let requested_tag_ids: Vec<Uuid> = tag::Entity::find()
    //                 .select_only()
    //                 .columns([tag::Column::Id])
    //                 .filter(tag::Column::UserId.eq(params.user_id))
    //                 .filter(tag::Column::Id.is_in(params.tag_ids))
    //                 .into_tuple()
    //                 .all(txn)
    //                 .await?;
    //             let tag_ids_to_link = requested_tag_ids.iter().filter(|id| !linked_tag_ids.contains(id));
    //             let tag_ids_to_delete = linked_tag_ids
    //                 .iter()
    //                 .filter(|linked_tag_id| !requested_tag_ids.contains(linked_tag_id))
    //                 .map(|id| *id);

    //             let tag_links_to_create =
    //                 tag_ids_to_link
    //                     .into_iter()
    //                     .map(|tag_id| thinking_notes_tags::ActiveModel {
    //                         thinking_note_id: Set(thinking_note.id),
    //                         tag_id: Set(*tag_id),
    //                     });
    //             thinking_notes_tags::Entity::insert_many(tag_links_to_create)
    //                 .exec(txn)
    //                 .await
    //                 .map_err(map_thinking_notes_tags_db_error)?;

    //             thinking_notes_tags::Entity::delete_many()
    //                 .filter(thinking_notes_tags::Column::ThinkingNoteId.eq(thinking_note.id))
    //                 .filter(thinking_notes_tags::Column::TagId.is_in(tag_ids_to_delete))
    //                 .exec(txn)
    //                 .await?;

    //             Ok(thinking_note.into())
    //         })
    //         .await?;

    //     Ok(thinking_note)
    // }

    // async fn delete(&self, thinking_note_id: Uuid, user_id: Uuid) -> Result<(), ThinkingNoteServiceError> {
    //     Entity::delete_by_id(thinking_note_id)
    //         .filter(Column::UserId.eq(user_id))
    //         .exec(self.db)
    //         .await?;

    //     Ok(())
    // }
}

fn map_thinking_notes_tags_db_error(e: DbErr) -> ThinkingNoteServiceError {
    match &e {
        DbErr::Query(SqlxError(err)) => match err.as_database_error() {
            Some(db_err) => match db_err.constraint() {
                // This should not happen, but just in case.
                Some("fk-thinking_note_tags-tag_id") => ThinkingNoteServiceError::InvalidTagId(),
                _ => e.into(),
            },
            None => e.into(),
        },
        _ => e.into(),
    }
}
