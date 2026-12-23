use domain_services::{
    journal_service::{JournalService, JournalServiceQuery, SearchJournalsQuery},
    Db,
};

use entities::user as user_entity;
use thiserror::Error;

use crate::journal::types::{JournalSearchRequest, JournalVisibleWithTags};

#[derive(Debug, Error)]
pub enum SearchJournalError {
    #[error("{0}")]
    InternalServerError(String),
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        params.text.is_some = params.text.is_some(),
        params.tag_ids.len = params.tag_ids.len(),
    ),
    skip_all
)]
pub async fn search_journals<'a>(
    user: user_entity::Model,
    params: JournalSearchRequest,
    db: &Db,
) -> Result<Vec<JournalVisibleWithTags>, SearchJournalError> {
    let text_query = params.text.map_or(vec![], |text| {
        text.split([' ', '　']).map(|t| t.to_string()).collect::<Vec<_>>()
    });
    let journal_service = JournalService::init(db);
    let journals = journal_service
        .search(SearchJournalsQuery {
            user_id: user.id,
            tag_ids: Some(params.tag_ids),
            text_query: Some(text_query),
        })
        .await
        .map_err(|e| SearchJournalError::InternalServerError(e.to_string()))?;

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
