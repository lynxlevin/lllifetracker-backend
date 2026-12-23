use std::future::Future;

use entities::reading_note::{Column, Entity};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect};
use uuid::Uuid;

use crate::reading_note_service::{ReadingNoteService, ReadingNoteServiceError};

pub trait ReadingNoteServiceQuery {
    fn list_titles(&self, user_id: Uuid) -> impl Future<Output = Result<Vec<String>, ReadingNoteServiceError>>;
}

impl ReadingNoteServiceQuery for ReadingNoteService<'_> {
    async fn list_titles(&self, user_id: Uuid) -> Result<Vec<String>, ReadingNoteServiceError> {
        let mut titles = Entity::find()
            .select_only()
            .column(Column::Title)
            .filter(Column::UserId.eq(user_id))
            .order_by_desc(Column::UpdatedAt)
            .into_tuple()
            .all(self.db)
            .await?;
        titles.dedup();
        Ok(titles)
    }
}
