use domain_services::{
    journal_service::{JournalService, JournalServiceQuery},
    Db,
};

use entities::user as user_entity;
use thiserror::Error;

use crate::journal::types::JournalVisibleWithTags;

#[derive(Debug, Error)]
pub enum ListJournalError {
    #[error("{0}")]
    InternalServerError(String),
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
    ),
    skip_all
)]
pub async fn list_journals<'a>(
    user: user_entity::Model,
    db: &Db,
) -> Result<Vec<JournalVisibleWithTags>, ListJournalError> {
    let journal_service = JournalService::init(db);
    let journals = journal_service
        .list(user.id)
        .await
        .map_err(|e| ListJournalError::InternalServerError(e.to_string()))?;

    Ok(journals
        .into_iter()
        .map(|j| JournalVisibleWithTags {
            diary: j.diary,
            reading_note: j.reading_note,
            thinking_note: j.thinking_note,
            kind: j.kind,
        })
        .collect())
}
