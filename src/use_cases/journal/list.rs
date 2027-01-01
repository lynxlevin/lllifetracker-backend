use chrono::NaiveDate;
use domain_services::{
    journal_service::{JournalService, JournalServiceQuery, ListJournalsQuery},
    Db,
};

use db_adapters::user_adapter::Model as UserModel;
use serde::Deserialize;
use thiserror::Error;
use tracing::Value;

use crate::journal::types::JournalVisible;

#[derive(Debug, Error)]
pub enum ListJournalError {
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    InternalServerError(String),
}

#[derive(Deserialize, Debug, Clone)]
pub struct JournalListQuery {
    pub date_gte: Option<NaiveDate>,
    pub date_lte: Option<NaiveDate>,
}
impl JournalListQuery {
    fn to_string(&self) -> String {
        let Self { date_gte, date_lte } = self;
        let date_gte = date_gte
            .and_then(|dt| Some(dt.to_string()))
            .unwrap_or("None".to_string());
        let date_lte = date_lte
            .and_then(|dt| Some(dt.to_string()))
            .unwrap_or("None".to_string());
        format!("date_gte={date_gte}, date_lte={date_lte}",)
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        query = query.to_string(),
    ),
    skip_all
)]
pub async fn list_journals<'a>(
    user: UserModel,
    query: JournalListQuery,
    db: &Db,
) -> Result<Vec<JournalVisible>, ListJournalError> {
    let query = parse_query(query, &user)?;
    let journal_service = JournalService::init(db);
    let journals = journal_service
        .list(query)
        .await
        .map_err(|e| ListJournalError::InternalServerError(e.to_string()))?;

    Ok(journals
        .into_iter()
        .map(|j| JournalVisible {
            diary: j.diary,
            reading_note: j.reading_note,
            thinking_note: j.thinking_note,
            kind: j.kind,
        })
        .collect())
}

fn parse_query(query: JournalListQuery, user: &UserModel) -> Result<ListJournalsQuery, ListJournalError> {
    let user_time_dt_gte = query
        .date_gte
        .and_then(|date_gte| {
            Some(
                user.timezone
                    .get_start_of_day(date_gte)
                    .map_err(|_| ListJournalError::ValidationError("Invalid date_gte.".to_string())),
            )
        })
        .transpose()?;
    let user_time_dt_lte = query
        .date_lte
        .and_then(|date_lte| {
            Some(
                user.timezone
                    .get_end_of_day(date_lte)
                    .map_err(|_| ListJournalError::ValidationError("Invalid date_lte.".to_string())),
            )
        })
        .transpose()?;
    Ok(ListJournalsQuery { user_id: user.id, user_time_dt_gte, user_time_dt_lte })
}
