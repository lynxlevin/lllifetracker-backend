use domain_services::{
    diary_service::{DiaryService, DiaryServiceError, DiaryServiceQuery, DiaryWithTag},
    Db,
};
use entities::user as user_entity;
use thiserror::Error;
use uuid::Uuid;

use crate::{
    journal::{
        diaries::types::{DiaryListQuery, DiaryVisibleWithTags},
        types::IntoJournalVisibleWithTags,
    },
    tags::types::TagVisible,
};

#[derive(Debug, Error)]
pub enum ListDiaryError {
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DiaryServiceError> for ListDiaryError {
    fn from(e: DiaryServiceError) -> Self {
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
pub async fn list_diaries<'a>(
    user: user_entity::Model,
    db: &Db,
    params: DiaryListQuery,
) -> Result<Vec<DiaryVisibleWithTags>, ListDiaryError> {
    let params = validate_params(params)?;
    let diary_service = DiaryService::init(db);
    let diaries = diary_service
        // MYMEMO: validate_paramsをparse_paramsにしてリファクタ
        .search(user.id, vec![], params.tag_id_or.or(Some(vec![])).unwrap())
        .await?;

    let mut res: Vec<DiaryVisibleWithTags> = vec![];
    for diary in diaries {
        let tag = match diary.tag_id {
            Some(_) => Some(TagVisible {
                id: diary.tag_id.unwrap(),
                name: diary.tag_name.clone().unwrap(),
                r#type: diary.tag_type.unwrap(),
                created_at: diary.tag_created_at.unwrap(),
            }),
            None => None,
        };
        if first_to_process(&res, &diary) {
            let res_diary = DiaryVisibleWithTags::from((diary, tag));
            res.push(res_diary);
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

fn validate_params(params: DiaryListQuery) -> Result<QueryParam, ListDiaryError> {
    let tag_id_or: Option<Vec<Uuid>> = params.tag_id_or.and_then(|tag_id_or| {
        Some(
            tag_id_or
                .split(',')
                .map(|tag_id| {
                    Uuid::parse_str(tag_id)
                        .map_err(|_| ListDiaryError::ValidationError("Invalid tag_id format.".to_string()))
                })
                .filter(|tag_id| tag_id.is_ok())
                .map(|tag_id| tag_id.unwrap())
                .collect(),
        )
    });

    Ok(QueryParam { tag_id_or })
}

fn first_to_process(res: &Vec<DiaryVisibleWithTags>, diary: &DiaryWithTag) -> bool {
    res.is_empty() || res.last().unwrap().id != diary.id
}
