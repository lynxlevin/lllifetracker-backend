use common::db::Db;
use sea_orm::{DbConn, TransactionError};
use thiserror::Error;

pub use entities::direction::DisplayType;

mod direction_mutation;
mod direction_query;

pub use direction_mutation::*;
pub use direction_query::*;

#[derive(Debug, Error)]
pub enum DirectionServiceError {
    #[error(transparent)]
    DbErr(#[from] sea_orm::DbErr),
    #[error("Direction cannot be found.")]
    DirectionNotFound(),
}
impl From<TransactionError<DirectionServiceError>> for DirectionServiceError {
    fn from(value: TransactionError<DirectionServiceError>) -> Self {
        match value {
            TransactionError::Connection(e) => e.into(),
            TransactionError::Transaction(e) => e,
        }
    }
}

#[derive(Clone)]
pub struct DirectionService<'a> {
    pub db: &'a DbConn,
}

impl<'a> DirectionService<'a> {
    pub fn init(db: &'a Db) -> Self {
        Self { db: &db.db }
    }
}
