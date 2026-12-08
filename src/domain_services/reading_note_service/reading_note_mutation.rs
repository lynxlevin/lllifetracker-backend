use std::future::Future;

use chrono::NaiveDate;
use entities::{
    reading_note::{ActiveModel, Model},
    reading_notes_tags, tag,
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DbErr, EntityTrait, QueryFilter, QuerySelect,
    RuntimeErr::SqlxError,
};
use uuid::Uuid;

use crate::reading_note_service::{ReadingNoteService, ReadingNoteServiceError};

#[derive(Debug, Clone)]
pub struct ReadingNoteCreateWithTagsParams {
    pub title: String,
    pub page_number: i16,
    pub text: String,
    pub date: NaiveDate,
    pub tag_ids: Vec<Uuid>,
    pub user_id: Uuid,
}
// #[derive(Debug, Clone)]
// pub struct ReadingNoteUpdateWithTagsParams {
//     pub text: Option<String>,
//     pub date: NaiveDate,
//     pub tag_ids: Vec<Uuid>,
//     pub reading_note_id: Uuid,
//     pub user_id: Uuid,
// }

pub trait ReadingNoteServiceMutation {
    fn create_with_tags(
        &self,
        params: ReadingNoteCreateWithTagsParams,
    ) -> impl Future<Output = Result<Model, ReadingNoteServiceError>>;
    // fn update_with_tags(
    //     &self,
    //     params: ReadingNoteUpdateWithTagsParams,
    // ) -> impl Future<Output = Result<Model, ReadingNoteServiceError>>;
    // fn delete(
    //     &self,
    //     reading_note_id: Uuid,
    //     user_id: Uuid,
    // ) -> impl Future<Output = Result<(), ReadingNoteServiceError>>;
}

impl ReadingNoteServiceMutation for ReadingNoteService<'_> {
    async fn create_with_tags(
        &self,
        params: ReadingNoteCreateWithTagsParams,
    ) -> Result<Model, ReadingNoteServiceError> {
        let reading_note = self
            .db
            .transaction_async(async |txn| {
                let reading_note = ActiveModel {
                    user_id: Set(params.user_id),
                    title: Set(params.title.to_owned()),
                    page_number: Set(params.page_number),
                    text: Set(params.text.to_owned()),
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
                    .map(|tag_id| reading_notes_tags::ActiveModel {
                        reading_note_id: Set(reading_note.id),
                        tag_id: Set(tag_id),
                    });

                reading_notes_tags::Entity::insert_many(tag_links)
                    .exec(txn)
                    .await
                    .map_err(map_reading_notes_tags_db_error)?;

                Ok(reading_note)
            })
            .await?;

        Ok(reading_note)
    }

    // async fn update_with_tags(
    //     &self,
    //     params: ReadingNoteUpdateWithTagsParams,
    // ) -> Result<Model, ReadingNoteServiceError> {
    //     let reading_note =
    //         self.db
    //             .transaction_async(async |txn| {
    //                 let reading_note = Entity::load()
    //                     .with(tag::Entity)
    //                     .filter(Column::Id.eq(params.reading_note_id))
    //                     .filter(Column::UserId.eq(params.user_id))
    //                     .one(txn)
    //                     .await?
    //                     .ok_or(ReadingNoteServiceError::ReadingNoteNotFound())?;

    //                 let reading_note = reading_note
    //                     .into_active_model()
    //                     .set_text(params.text)
    //                     .set_date(params.date)
    //                     .update(txn)
    //                     .await?;

    //                 let linked_tag_ids = reading_note
    //                     .tags
    //                     .clone()
    //                     .into_iter()
    //                     .map(|tag| tag.id)
    //                     .collect::<Vec<_>>();
    //                 let requested_tag_ids: Vec<Uuid> = tag::Entity::find()
    //                     .select_only()
    //                     .columns([tag::Column::Id])
    //                     .filter(tag::Column::UserId.eq(params.user_id))
    //                     .filter(tag::Column::Id.is_in(params.tag_ids))
    //                     .into_tuple()
    //                     .all(txn)
    //                     .await?;
    //                 let tag_ids_to_link = requested_tag_ids.iter().filter(|id| !linked_tag_ids.contains(id));
    //                 let tag_ids_to_delete = linked_tag_ids
    //                     .iter()
    //                     .filter(|linked_tag_id| !requested_tag_ids.contains(linked_tag_id))
    //                     .map(|id| *id);

    //                 let tag_links_to_create = tag_ids_to_link.into_iter().map(|tag_id| {
    //                     reading_notes_tags::ActiveModel { reading_note_id: Set(reading_note.id), tag_id: Set(*tag_id) }
    //                 });
    //                 reading_notes_tags::Entity::insert_many(tag_links_to_create)
    //                     .exec(txn)
    //                     .await
    //                     .map_err(map_reading_notes_tags_db_error)?;

    //                 reading_notes_tags::Entity::delete_many()
    //                     .filter(reading_notes_tags::Column::ReadingNoteId.eq(reading_note.id))
    //                     .filter(reading_notes_tags::Column::TagId.is_in(tag_ids_to_delete))
    //                     .exec(txn)
    //                     .await?;

    //                 Ok(reading_note.into())
    //             })
    //             .await?;

    //     Ok(reading_note)
    // }

    // async fn delete(&self, reading_note_id: Uuid, user_id: Uuid) -> Result<(), ReadingNoteServiceError> {
    //     Entity::delete_by_id(reading_note_id)
    //         .filter(Column::UserId.eq(user_id))
    //         .exec(self.db)
    //         .await?;

    //     Ok(())
    // }
}

fn map_reading_notes_tags_db_error(e: DbErr) -> ReadingNoteServiceError {
    match &e {
        DbErr::Query(SqlxError(err)) => match err.as_database_error() {
            Some(db_err) => match db_err.constraint() {
                // This should not happen, but just in case.
                Some("fk-book_excerpts_tags-tag_id") => ReadingNoteServiceError::InvalidTagId(),
                Some("fk-reading_notes_tags-tag_id") => ReadingNoteServiceError::InvalidTagId(),
                _ => e.into(),
            },
            None => e.into(),
        },
        _ => e.into(),
    }
}
