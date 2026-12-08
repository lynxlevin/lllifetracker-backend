use domain_services::{
    reading_note_service::{
        ReadingNoteService, ReadingNoteServiceError, ReadingNoteServiceQuery, ReadingNoteWithTag,
    },
    Db,
};
use entities::user as user_entity;
use thiserror::Error;
use uuid::Uuid;

use crate::{
    journal::{
        reading_notes::types::{ReadingNoteListQuery, ReadingNoteVisibleWithTags},
        types::IntoJournalVisibleWithTags,
    },
    tags::types::TagVisible,
};

#[derive(Debug, Error)]
pub enum ListReadingNoteError {
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ReadingNoteServiceError> for ListReadingNoteError {
    fn from(e: ReadingNoteServiceError) -> Self {
        match e {
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        params.tag_id_or.is_some = params.tag_id_or.is_some(),
    ),
    skip_all
)]
pub async fn list_reading_notes<'a>(
    user: user_entity::Model,
    db: &Db,
    params: ReadingNoteListQuery,
) -> Result<Vec<ReadingNoteVisibleWithTags>, ListReadingNoteError> {
    let params = validate_params(params)?;
    let reading_note_service = ReadingNoteService::init(db);
    let reading_notes = reading_note_service
        // MYMEMO: validate_paramsをparse_paramsにしてリファクタ
        .search(user.id, vec![], params.tag_id_or.or(Some(vec![])).unwrap())
        .await?;

    let mut res: Vec<ReadingNoteVisibleWithTags> = vec![];
    for reading_note in reading_notes {
        let tag = match reading_note.tag_id {
            Some(_) => Some(TagVisible {
                id: reading_note.tag_id.unwrap(),
                name: reading_note.tag_name.clone().unwrap(),
                r#type: reading_note.tag_type.unwrap(),
                created_at: reading_note.tag_created_at.unwrap(),
            }),
            None => None,
        };
        if first_to_process(&res, &reading_note) {
            let res_reading_note = ReadingNoteVisibleWithTags::from((reading_note, tag));
            res.push(res_reading_note);
        } else {
            if let Some(t) = tag {
                res.last_mut().unwrap().push_tag(t);
            }
        }
    }

    Ok(res)
}

struct QueryParam {
    tag_id_or: Option<Vec<Uuid>>,
}

fn validate_params(params: ReadingNoteListQuery) -> Result<QueryParam, ListReadingNoteError> {
    let tag_id_or: Option<Vec<Uuid>> = params.tag_id_or.and_then(|tag_id_or| {
        Some(
            tag_id_or
                .split(',')
                .map(|tag_id| {
                    Uuid::parse_str(tag_id)
                        .map_err(|_| ListReadingNoteError::ValidationError("Invalid tag_id format.".to_string()))
                })
                .filter(|tag_id| tag_id.is_ok())
                .map(|tag_id| tag_id.unwrap())
                .collect(),
        )
    });

    Ok(QueryParam { tag_id_or })
}

fn first_to_process(res: &Vec<ReadingNoteVisibleWithTags>, reading_note: &ReadingNoteWithTag) -> bool {
    res.is_empty() || res.last().unwrap().id != reading_note.id
}
