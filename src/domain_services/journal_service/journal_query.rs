use std::{
    collections::{HashMap, VecDeque},
    future::Future,
    vec::IntoIter,
};

use chrono::{DateTime, FixedOffset, NaiveDate};
use entities::{
    action, ambition, diaries_tags, diary, direction, reading_note, reading_notes_tags,
    tag::{self, Model, TagType},
    thinking_note, thinking_note_tags, JournalKind,
};
use sea_orm::{
    prelude::Expr, ColumnTrait, Condition, ConnectionTrait, EntityTrait, JoinType::LeftJoin, QueryFilter,
    QueryOrder, QuerySelect, QueryTrait, RelationTrait,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::journal_service::{JournalService, JournalServiceError};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct TagVisible {
    pub id: uuid::Uuid,
    pub name: String,
    pub r#type: TagType,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
}
impl From<(&Model, String)> for TagVisible {
    fn from(value: (&Model, String)) -> Self {
        Self { id: value.0.id, name: value.1, r#type: value.0.r#type.clone(), created_at: value.0.created_at }
    }
}

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct DiaryVisibleWithTags {
    pub id: uuid::Uuid,
    pub text: Option<String>,
    pub date: chrono::NaiveDate,
    pub tags: Vec<TagVisible>,
}
#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct ReadingNoteVisibleWithTags {
    pub id: uuid::Uuid,
    pub title: String,
    pub page_number: i16,
    pub text: String,
    pub date: chrono::NaiveDate,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
    pub tags: Vec<TagVisible>,
}
#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct ThinkingNoteVisibleWithTags {
    pub id: Uuid,
    pub question: Option<String>,
    pub thought: Option<String>,
    pub answer: Option<String>,
    pub resolved_at: Option<DateTime<FixedOffset>>,
    pub created_at: DateTime<FixedOffset>,
    pub updated_at: DateTime<FixedOffset>,
    pub tags: Vec<TagVisible>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct JournalVisibleWithTags {
    pub diary: Option<DiaryVisibleWithTags>,
    pub reading_note: Option<ReadingNoteVisibleWithTags>,
    pub thinking_note: Option<ThinkingNoteVisibleWithTags>,
    pub kind: JournalKind,
    pub sort_key: NaiveDate,
}

pub struct SearchJournalsQuery {
    pub user_id: Uuid,
    pub tag_ids: Option<Vec<Uuid>>,
    pub text_query: Option<Vec<String>>,
}

pub trait JournalServiceQuery {
    fn list(
        &self,
        user_id: Uuid,
    ) -> impl Future<Output = Result<Vec<JournalVisibleWithTags>, JournalServiceError>>;
    fn search(
        &self,
        query: SearchJournalsQuery,
    ) -> impl Future<Output = Result<Vec<JournalVisibleWithTags>, JournalServiceError>>;
}

// MYMEMO: フロントも整理が必要
impl JournalServiceQuery for JournalService<'_> {
    async fn list(&self, user_id: Uuid) -> Result<Vec<JournalVisibleWithTags>, JournalServiceError> {
        let tag_origins = fetch_tag_origins(user_id, self.db).await?;

        // MYMEMO: 共通化したい
        let diaries = diary::Entity::load()
            .with(tag::Entity)
            .filter(
                diary::Column::Id.in_subquery(
                    diary::Entity::find()
                        .join_rev(LeftJoin, diaries_tags::Relation::Diary.def())
                        .select_only()
                        .column(diary::Column::Id)
                        .filter(diary::Column::UserId.eq(user_id))
                        .into_query(),
                ),
            )
            .order_by_desc(diary::Column::Date)
            .order_by_desc(diary::Column::Id)
            .all(self.db)
            .await?;
        let reading_notes = reading_note::Entity::load()
            .with(tag::Entity)
            .filter(
                reading_note::Column::Id.in_subquery(
                    reading_note::Entity::find()
                        .join_rev(LeftJoin, reading_notes_tags::Relation::ReadingNote.def())
                        .select_only()
                        .column(reading_note::Column::Id)
                        .filter(reading_note::Column::UserId.eq(user_id))
                        .into_query(),
                ),
            )
            .order_by_desc(reading_note::Column::Date)
            .order_by_desc(reading_note::Column::Id)
            .all(self.db)
            .await?;
        let thinking_notes = thinking_note::Entity::load()
            .with(tag::Entity)
            .filter(
                thinking_note::Column::Id.in_subquery(
                    thinking_note::Entity::find()
                        .join_rev(LeftJoin, thinking_note_tags::Relation::ThinkingNote.def())
                        .select_only()
                        .column(thinking_note::Column::Id)
                        .filter(thinking_note::Column::UserId.eq(user_id))
                        .into_query(),
                ),
            )
            .order_by_desc(thinking_note::Column::ResolvedAt)
            .order_by_desc(thinking_note::Column::UpdatedAt)
            .all(self.db)
            .await?;

        // MYMEMO: searchと全く同じ。でも上記の共通化メソッドには盛り込みたくない
        let mut diaries = diaries
            .into_iter()
            .map(|d| JournalVisibleWithTags {
                diary: Some(DiaryVisibleWithTags {
                    id: d.id,
                    text: d.text,
                    date: d.date,
                    tags: map_tags(d.tags.into_iter(), &tag_origins),
                }),
                reading_note: None,
                thinking_note: None,
                kind: JournalKind::Diary,
                sort_key: d.date,
            })
            .collect::<VecDeque<_>>();
        let mut reading_notes = reading_notes
            .into_iter()
            .map(|r| JournalVisibleWithTags {
                diary: None,
                reading_note: Some(ReadingNoteVisibleWithTags {
                    id: r.id,
                    title: r.title,
                    page_number: r.page_number,
                    text: r.text,
                    date: r.date,
                    created_at: r.created_at,
                    updated_at: r.updated_at,
                    tags: map_tags(r.tags.into_iter(), &tag_origins),
                }),
                thinking_note: None,
                kind: JournalKind::ReadingNote,
                sort_key: r.date,
            })
            .collect::<VecDeque<_>>();
        let mut thinking_notes = thinking_notes
            .into_iter()
            .map(|t| JournalVisibleWithTags {
                diary: None,
                reading_note: None,
                thinking_note: Some(ThinkingNoteVisibleWithTags {
                    id: t.id,
                    question: t.question,
                    thought: t.thought,
                    answer: t.answer,
                    resolved_at: t.resolved_at,
                    created_at: t.created_at,
                    updated_at: t.updated_at,
                    tags: map_tags(t.tags.into_iter(), &tag_origins),
                }),
                kind: JournalKind::ThinkingNote,
                sort_key: t.resolved_at.unwrap_or(t.updated_at).date_naive(),
            })
            .collect::<VecDeque<_>>();

        let mut res = vec![];
        let count = diaries.len() + reading_notes.len() + thinking_notes.len();

        let mut first_thinking_note_is_unresolved = thinking_notes
            .front()
            .is_some_and(|t| t.thinking_note.as_ref().unwrap().resolved_at.is_none());

        for _ in 0..count {
            if first_thinking_note_is_unresolved {
                res.push(thinking_notes.pop_front().unwrap().into());
                first_thinking_note_is_unresolved = thinking_notes
                    .front()
                    .is_some_and(|t| t.thinking_note.as_ref().unwrap().resolved_at.is_none());
                continue;
            }

            let diary_remains = diaries.len() > 0;
            let reading_note_remains = reading_notes.len() > 0;
            let thinking_note_remains = thinking_notes.len() > 0;

            let first = match (diary_remains, reading_note_remains, thinking_note_remains) {
                (true, false, false) => diaries.pop_front().unwrap().into(),
                (false, true, false) => reading_notes.pop_front().unwrap().into(),
                (false, false, true) => thinking_notes.pop_front().unwrap().into(),
                (true, true, false) => get_newer(&mut diaries, &mut reading_notes).pop_front().unwrap().into(),
                (true, false, true) => get_newer(&mut diaries, &mut thinking_notes).pop_front().unwrap().into(),
                (false, true, true) => get_newer(&mut reading_notes, &mut thinking_notes)
                    .pop_front()
                    .unwrap()
                    .into(),
                (true, true, true) => get_newer(get_newer(&mut diaries, &mut reading_notes), &mut thinking_notes)
                    .pop_front()
                    .unwrap()
                    .into(),
                (false, false, false) => unreachable!("This should not happen, (None, None, None)."),
            };
            res.push(first);
        }

        Ok(res)
    }

    async fn search(
        &self,
        query: SearchJournalsQuery,
    ) -> Result<Vec<JournalVisibleWithTags>, JournalServiceError> {
        let SearchJournalsQuery { user_id, tag_ids, text_query } = query;
        let tag_origins = fetch_tag_origins(user_id, self.db).await?;

        let diaries = diary::Entity::load()
            .with(tag::Entity)
            .filter(
                diary::Column::Id.in_subquery(
                    diary::Entity::find()
                        .join_rev(LeftJoin, diaries_tags::Relation::Diary.def())
                        .select_only()
                        .column(diary::Column::Id)
                        .filter(diary::Column::UserId.eq(user_id))
                        .filter(if text_query.as_ref().is_some_and(|texts| texts.len() > 0) {
                            let mut text_cond = Condition::all();
                            for text in text_query.as_ref().unwrap() {
                                text_cond = text_cond.add(diary::Column::Text.contains(text));
                            }
                            text_cond
                        } else {
                            Condition::all()
                        })
                        .filter(if tag_ids.as_ref().is_some_and(|ids| ids.len() > 0) {
                            diaries_tags::Column::TagId.is_in(tag_ids.clone().unwrap())
                        } else {
                            Expr::Constant(true.into())
                        })
                        .into_query(),
                ),
            )
            .order_by_desc(diary::Column::Date)
            .order_by_desc(diary::Column::Id)
            .all(self.db)
            .await?;
        let reading_notes = reading_note::Entity::load()
            .with(tag::Entity)
            .filter(
                reading_note::Column::Id.in_subquery(
                    reading_note::Entity::find()
                        .join_rev(LeftJoin, reading_notes_tags::Relation::ReadingNote.def())
                        .select_only()
                        .column(reading_note::Column::Id)
                        .filter(reading_note::Column::UserId.eq(user_id))
                        .filter(if text_query.as_ref().is_some_and(|texts| texts.len() > 0) {
                            let mut text_cond = Condition::all();
                            for text in text_query.as_ref().unwrap() {
                                text_cond = text_cond.add(
                                    Condition::any()
                                        .add(reading_note::Column::Title.contains(text))
                                        .add(reading_note::Column::Text.contains(text)),
                                );
                            }
                            text_cond
                        } else {
                            Condition::all()
                        })
                        .filter(if tag_ids.as_ref().is_some_and(|ids| ids.len() > 0) {
                            reading_notes_tags::Column::TagId.is_in(tag_ids.clone().unwrap())
                        } else {
                            Expr::Constant(true.into())
                        })
                        .into_query(),
                ),
            )
            .order_by_desc(reading_note::Column::Date)
            .order_by_desc(reading_note::Column::Id)
            .all(self.db)
            .await?;
        let thinking_notes = thinking_note::Entity::load()
            .with(tag::Entity)
            .filter(
                thinking_note::Column::Id.in_subquery(
                    thinking_note::Entity::find()
                        .join_rev(LeftJoin, thinking_note_tags::Relation::ThinkingNote.def())
                        .select_only()
                        .column(thinking_note::Column::Id)
                        .filter(thinking_note::Column::UserId.eq(user_id))
                        .filter(if text_query.as_ref().is_some_and(|texts| texts.len() > 0) {
                            let mut text_cond = Condition::all();
                            for text in text_query.as_ref().unwrap() {
                                text_cond = text_cond.add(
                                    Condition::any()
                                        .add(thinking_note::Column::Question.contains(text))
                                        .add(thinking_note::Column::Thought.contains(text))
                                        .add(thinking_note::Column::Answer.contains(text)),
                                );
                            }
                            text_cond
                        } else {
                            Condition::all()
                        })
                        .filter(if tag_ids.as_ref().is_some_and(|ids| ids.len() > 0) {
                            thinking_note_tags::Column::TagId.is_in(tag_ids.clone().unwrap())
                        } else {
                            Expr::Constant(true.into())
                        })
                        .into_query(),
                ),
            )
            .order_by_desc(thinking_note::Column::ResolvedAt)
            .order_by_desc(thinking_note::Column::UpdatedAt)
            .all(self.db)
            .await?;

        let mut diaries = diaries
            .into_iter()
            .map(|d| JournalVisibleWithTags {
                diary: Some(DiaryVisibleWithTags {
                    id: d.id,
                    text: d.text,
                    date: d.date,
                    tags: map_tags(d.tags.into_iter(), &tag_origins),
                }),
                reading_note: None,
                thinking_note: None,
                kind: JournalKind::Diary,
                sort_key: d.date,
            })
            .collect::<VecDeque<_>>();
        let mut reading_notes = reading_notes
            .into_iter()
            .map(|r| JournalVisibleWithTags {
                diary: None,
                reading_note: Some(ReadingNoteVisibleWithTags {
                    id: r.id,
                    title: r.title,
                    page_number: r.page_number,
                    text: r.text,
                    date: r.date,
                    created_at: r.created_at,
                    updated_at: r.updated_at,
                    tags: map_tags(r.tags.into_iter(), &tag_origins),
                }),
                thinking_note: None,
                kind: JournalKind::ReadingNote,
                sort_key: r.date,
            })
            .collect::<VecDeque<_>>();
        let mut thinking_notes = thinking_notes
            .into_iter()
            .map(|t| JournalVisibleWithTags {
                diary: None,
                reading_note: None,
                thinking_note: Some(ThinkingNoteVisibleWithTags {
                    id: t.id,
                    question: t.question,
                    thought: t.thought,
                    answer: t.answer,
                    resolved_at: t.resolved_at,
                    created_at: t.created_at,
                    updated_at: t.updated_at,
                    tags: map_tags(t.tags.into_iter(), &tag_origins),
                }),
                kind: JournalKind::ThinkingNote,
                sort_key: t.resolved_at.unwrap_or(t.updated_at).date_naive(),
            })
            .collect::<VecDeque<_>>();

        let mut res = vec![];
        let count = diaries.len() + reading_notes.len() + thinking_notes.len();

        let mut first_thinking_note_is_unresolved = thinking_notes
            .front()
            .is_some_and(|t| t.thinking_note.as_ref().unwrap().resolved_at.is_none());

        for _ in 0..count {
            if first_thinking_note_is_unresolved {
                res.push(thinking_notes.pop_front().unwrap().into());
                first_thinking_note_is_unresolved = thinking_notes
                    .front()
                    .is_some_and(|t| t.thinking_note.as_ref().unwrap().resolved_at.is_none());
                continue;
            }

            let diary_remains = diaries.len() > 0;
            let reading_note_remains = reading_notes.len() > 0;
            let thinking_note_remains = thinking_notes.len() > 0;

            let first = match (diary_remains, reading_note_remains, thinking_note_remains) {
                (true, false, false) => diaries.pop_front().unwrap().into(),
                (false, true, false) => reading_notes.pop_front().unwrap().into(),
                (false, false, true) => thinking_notes.pop_front().unwrap().into(),
                (true, true, false) => get_newer(&mut diaries, &mut reading_notes).pop_front().unwrap().into(),
                (true, false, true) => get_newer(&mut diaries, &mut thinking_notes).pop_front().unwrap().into(),
                (false, true, true) => get_newer(&mut reading_notes, &mut thinking_notes)
                    .pop_front()
                    .unwrap()
                    .into(),
                (true, true, true) => get_newer(get_newer(&mut diaries, &mut reading_notes), &mut thinking_notes)
                    .pop_front()
                    .unwrap()
                    .into(),
                (false, false, false) => unreachable!("This should not happen, (None, None, None)."),
            };
            res.push(first);
        }

        Ok(res)
    }
}

fn get_newer<'a>(
    a: &'a mut VecDeque<JournalVisibleWithTags>,
    b: &'a mut VecDeque<JournalVisibleWithTags>,
) -> &'a mut VecDeque<JournalVisibleWithTags> {
    if a.front().unwrap().sort_key >= b.front().unwrap().sort_key {
        a
    } else {
        b
    }
}

struct TagOrigins {
    ambitions: HashMap<Uuid, ambition::Model>,
    directions: HashMap<Uuid, direction::Model>,
    actions: HashMap<Uuid, action::Model>,
}

async fn fetch_tag_origins(user_id: Uuid, db: &impl ConnectionTrait) -> Result<TagOrigins, JournalServiceError> {
    let ambitions = ambition::Entity::find()
        .filter(ambition::Column::UserId.eq(user_id))
        .all(db)
        .await?
        .into_iter()
        .fold(HashMap::new(), |mut acc, ambition| {
            acc.entry(ambition.id).or_insert(ambition);
            acc
        });
    let directions = direction::Entity::find()
        .filter(direction::Column::UserId.eq(user_id))
        .all(db)
        .await?
        .into_iter()
        .fold(HashMap::new(), |mut acc, direction| {
            acc.entry(direction.id).or_insert(direction);
            acc
        });
    let actions = action::Entity::find()
        .filter(action::Column::UserId.eq(user_id))
        .all(db)
        .await?
        .into_iter()
        .fold(HashMap::new(), |mut acc, action| {
            acc.entry(action.id).or_insert(action);
            acc
        });
    Ok(TagOrigins { ambitions, directions, actions })
}

fn map_tags(tags: IntoIter<tag::ModelEx>, tag_origins: &TagOrigins) -> Vec<TagVisible> {
    let mut tags = tags
        .map(|t| {
            let (name, sort_key) = match t.r#type {
                TagType::Ambition => {
                    let ambition = tag_origins.ambitions.get(&t.ambition_id.unwrap());
                    match ambition {
                        Some(a) => (a.name.clone(), a.created_at),
                        None => (String::default(), t.created_at),
                    }
                }
                TagType::Direction => {
                    let direction = tag_origins.directions.get(&t.direction_id.unwrap());
                    match direction {
                        Some(d) => (d.name.clone(), d.created_at),
                        None => (String::default(), t.created_at),
                    }
                }
                TagType::Action => {
                    let action = tag_origins.actions.get(&t.action_id.unwrap());
                    match action {
                        Some(a) => (a.name.clone(), a.created_at),
                        None => (String::default(), t.created_at),
                    }
                }
                TagType::Plain => (t.name.unwrap_or(String::default()), t.created_at),
            };
            (
                TagVisible { id: t.id, name, r#type: t.r#type, created_at: t.created_at },
                sort_key,
            )
        })
        .collect::<Vec<_>>();
    // MYMEMO: typeでのsortも必要。 orderなしでtagsを取ってきて、それでsortする方が早いかも
    tags.sort_by_key(|t| t.1);
    tags.into_iter().map(|t| t.0).collect()
}

// ↑ sea_ormの#3213がリリースされたら、fetch_tag_originsを以下に変えてmap_tagsを調整するとクエリを減らせる
// let tags_with_order = tag::Entity::load()
//     .with(ambition::Entity)
//     .with(direction::Entity)
//     .with(action::Entity)
//     .join(LeftJoin, tag::Relation::Ambition.def())
//     .join(LeftJoin, tag::Relation::Direction.def())
//     .join(LeftJoin, tag::Relation::Action.def())
//     .filter(tag::Column::UserId.eq(user_id))
//     .order_by_with_nulls(ambition::Column::CreatedAt, Asc, Last)
//     .order_by_with_nulls(direction::Column::CreatedAt, Asc, Last)
//     .order_by_with_nulls(action::Column::CreatedAt, Asc, Last)
//     .order_by_with_nulls(tag::Column::CreatedAt, Asc, Last)
//     .all(self.db)
//     .await?
//     .into_iter()
//     .enumerate()
//     .fold(HashMap::new(), |mut acc, (order, tag)| {
//         acc.entry(tag.id).or_insert(TagWithOrder {
//             tag: TagVisible {
//                 id: tag.id,
//                 name: match tag.r#type {
//                     TagType::Ambition => tag
//                         .ambition
//                         .into_option()
//                         .and_then(|ambition| Some(ambition.name))
//                         .unwrap_or(String::default()),
//                     TagType::Direction => tag
//                         .direction
//                         .into_option()
//                         .and_then(|direction| Some(direction.name))
//                         .unwrap_or(String::default()),
//                     TagType::Action => tag
//                         .action_item
//                         .into_option()
//                         .and_then(|action| Some(action.name))
//                         .unwrap_or(String::default()),
//                     TagType::Plain => tag.name.unwrap_or(String::default()),
//                 },
//                 r#type: tag.r#type,
//                 created_at: tag.created_at,
//             },
//             order,
//         });
//         acc
//     });
