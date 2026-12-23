use common::db::Db;
use sea_orm::{DbConn, TransactionError};
use thiserror::Error;

mod journal_query;

pub use journal_query::*;

#[derive(Debug, Error)]
pub enum JournalServiceError {
    #[error(transparent)]
    DbErr(#[from] sea_orm::DbErr),
}
impl From<TransactionError<JournalServiceError>> for JournalServiceError {
    fn from(value: TransactionError<JournalServiceError>) -> Self {
        match value {
            TransactionError::Connection(e) => e.into(),
            TransactionError::Transaction(e) => e,
        }
    }
}

#[derive(Clone)]
pub struct JournalService<'a> {
    pub db: &'a DbConn,
}

impl<'a> JournalService<'a> {
    pub fn init(db: &'a Db) -> Self {
        Self { db: &db.db }
    }
}
