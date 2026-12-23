use entities::{prelude::ReadingNote, reading_note};
use sea_orm::DerivePartialModel;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, DerivePartialModel, PartialEq, Debug)]
#[sea_orm(entity = "ReadingNote")]
pub struct ReadingNoteVisible {
    pub id: uuid::Uuid,
    pub title: String,
    pub page_number: i16,
    pub text: String,
    pub date: chrono::NaiveDate,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}

impl From<reading_note::Model> for ReadingNoteVisible {
    fn from(item: reading_note::Model) -> Self {
        ReadingNoteVisible {
            id: item.id,
            title: item.title,
            page_number: item.page_number,
            text: item.text,
            date: item.date,
            created_at: item.created_at,
            updated_at: item.updated_at,
        }
    }
}

#[derive(Deserialize, Debug, Serialize)]
pub struct ReadingNoteCreateRequest {
    pub title: String,
    pub page_number: i16,
    pub text: String,
    pub date: chrono::NaiveDate,
    pub tag_ids: Vec<uuid::Uuid>,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct ReadingNoteUpdateRequest {
    pub title: String,
    pub page_number: i16,
    pub text: String,
    pub date: chrono::NaiveDate,
    pub tag_ids: Vec<uuid::Uuid>,
}
