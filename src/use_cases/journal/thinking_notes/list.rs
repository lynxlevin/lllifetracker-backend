use domain_services::{
    thinking_note_service::{
        ThinkingNoteService, ThinkingNoteServiceError, ThinkingNoteServiceQuery, ThinkingNoteWithTag,
    },
    Db,
};
use entities::user as user_entity;
use thiserror::Error;
use uuid::Uuid;

use crate::{
    journal::{
        thinking_notes::types::{ThinkingNoteListQuery, ThinkingNoteVisibleWithTags},
        types::IntoJournalVisibleWithTags,
    },
    tags::types::TagVisible,
};

#[derive(Debug, Error)]
pub enum ListThinkingNotesError {
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ThinkingNoteServiceError> for ListThinkingNotesError {
    fn from(e: ThinkingNoteServiceError) -> Self {
        match e {
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        params.resolved.is_some = params.resolved.is_some(),
        params.tag_id_or.is_some = params.tag_id_or.is_some(),
    ),
    skip_all
)]
pub async fn list_thinking_notes<'a>(
    user: user_entity::Model,
    db: &Db,
    params: ThinkingNoteListQuery,
) -> Result<Vec<ThinkingNoteVisibleWithTags>, ListThinkingNotesError> {
    let params = validate_params(params)?;
    let thinking_note_service = ThinkingNoteService::init(db);
    let thinking_notes = thinking_note_service
        // MYMEMO: validate_paramsをparse_paramsにしてリファクタ
        .search(
            user.id,
            vec![],
            params.tag_id_or.or(Some(vec![])).unwrap(),
            params.resolved_at_is_null,
        )
        .await?;

    let mut res: Vec<ThinkingNoteVisibleWithTags> = vec![];
    for thinking_note in thinking_notes {
        let tag = match thinking_note.tag_id {
            Some(_) => Some(TagVisible {
                id: thinking_note.tag_id.unwrap(),
                name: thinking_note.tag_name.clone().unwrap(),
                r#type: thinking_note.tag_type.unwrap(),
                created_at: thinking_note.tag_created_at.unwrap(),
            }),
            None => None,
        };
        if first_to_process(&res, &thinking_note) {
            let res_thinking_note = ThinkingNoteVisibleWithTags::from((thinking_note, tag));
            res.push(res_thinking_note);
        } else {
            if let Some(t) = tag {
                res.last_mut().unwrap().push_tag(t);
            }
        }
    }

    Ok(res)
}

struct QueryParam {
    resolved_at_is_null: Option<bool>,
    tag_id_or: Option<Vec<Uuid>>,
}

fn validate_params(params: ThinkingNoteListQuery) -> Result<QueryParam, ListThinkingNotesError> {
    let tag_id_or: Option<Vec<Uuid>> = params.tag_id_or.and_then(|tag_id_or| {
        Some(
            tag_id_or
                .split(',')
                .map(|tag_id| {
                    Uuid::parse_str(tag_id)
                        .map_err(|_| ListThinkingNotesError::ValidationError("Invalid tag_id format.".to_string()))
                })
                .filter(|tag_id| tag_id.is_ok())
                .map(|tag_id| tag_id.unwrap())
                .collect(),
        )
    });

    Ok(QueryParam { tag_id_or, resolved_at_is_null: params.resolved.map(|r| !r) })
}

fn first_to_process(res: &Vec<ThinkingNoteVisibleWithTags>, thinking_note: &ThinkingNoteWithTag) -> bool {
    res.is_empty() || res.last().unwrap().id != thinking_note.id
}
