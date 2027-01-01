use std::{
    collections::{HashMap, VecDeque},
    future::Future,
};

use chrono::{DateTime, FixedOffset, NaiveDate, Utc};
pub use entities::JournalKind;
use entities::{
    action, ambition, diaries_tags, diary, direction, reading_note, reading_notes_tags,
    tag::{self, TagType},
    thinking_note, thinking_note_tags,
};
use sea_orm::{
    compound::HasMany, sea_query::IntoCondition, ColumnTrait, Condition, ConnectionTrait, EntityTrait,
    JoinType::LeftJoin, QueryFilter, QueryOrder, QuerySelect, QueryTrait, RelationTrait,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::journal_service::{JournalService, JournalServiceError};

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct TagVisible {
    pub id: uuid::Uuid,
    pub name: String,
    pub r#type: TagType,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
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
pub struct JournalVisible {
    pub diary: Option<DiaryVisibleWithTags>,
    pub reading_note: Option<ReadingNoteVisibleWithTags>,
    pub thinking_note: Option<ThinkingNoteVisibleWithTags>,
    pub kind: JournalKind,
    pub sort_key: NaiveDate,
}

pub struct ListJournalsQuery {
    pub user_id: Uuid,
    pub user_time_dt_gte: Option<DateTime<FixedOffset>>,
    pub user_time_dt_lte: Option<DateTime<FixedOffset>>,
}
pub struct SearchJournalsQuery {
    pub user_id: Uuid,
    pub tag_ids: Option<Vec<Uuid>>,
    pub text_query: Option<Vec<String>>,
}

pub trait JournalServiceQuery {
    fn list(
        &self,
        query: ListJournalsQuery,
    ) -> impl Future<Output = Result<Vec<JournalVisible>, JournalServiceError>>;
    fn search(
        &self,
        query: SearchJournalsQuery,
    ) -> impl Future<Output = Result<Vec<JournalVisible>, JournalServiceError>>;
}

impl JournalServiceQuery for JournalService<'_> {
    async fn list(&self, query: ListJournalsQuery) -> Result<Vec<JournalVisible>, JournalServiceError> {
        let ListJournalsQuery { user_id, user_time_dt_gte, user_time_dt_lte } = query;
        let diaries = get_diaries(
            Condition::all()
                .add(diary::Column::UserId.eq(user_id))
                .add_option(user_time_dt_gte.and_then(|dt| Some(diary::Column::Date.gte(dt))))
                .add_option(user_time_dt_lte.and_then(|dt| Some(diary::Column::Date.lte(dt)))),
            self.db,
        )
        .await?;
        let reading_notes = get_reading_notes(
            Condition::all()
                .add(reading_note::Column::UserId.eq(user_id))
                .add_option(user_time_dt_gte.and_then(|dt| Some(reading_note::Column::Date.gte(dt))))
                .add_option(user_time_dt_lte.and_then(|dt| Some(reading_note::Column::Date.lte(dt)))),
            self.db,
        )
        .await?;
        let query_includes_today = user_time_dt_lte.as_ref().is_some_and(|dt| dt >= &Utc::now());
        let thinking_notes = get_thinking_notes(
            Condition::all().add(thinking_note::Column::UserId.eq(user_id)).add(
                Condition::any()
                    .add(
                        Condition::all()
                            .add_option(
                                user_time_dt_gte.and_then(|dt| Some(thinking_note::Column::ResolvedAt.gte(dt))),
                            )
                            .add_option(
                                user_time_dt_lte.and_then(|dt| Some(thinking_note::Column::ResolvedAt.lte(dt))),
                            ),
                    )
                    .add_option(query_includes_today.then_some(thinking_note::Column::ResolvedAt.is_null())),
            ),
            self.db,
        )
        .await?;

        let tags_with_order = get_tags(user_id, self.db).await?;
        let diaries = diaries
            .into_iter()
            .map(|d| JournalVisible {
                diary: Some(DiaryVisibleWithTags {
                    id: d.id,
                    text: d.text,
                    date: d.date,
                    tags: sort_map_into_tags_visible(&d.tags, &tags_with_order),
                }),
                reading_note: None,
                thinking_note: None,
                kind: JournalKind::Diary,
                sort_key: d.date,
            })
            .collect::<VecDeque<_>>();
        let reading_notes = reading_notes
            .into_iter()
            .map(|r| JournalVisible {
                diary: None,
                reading_note: Some(ReadingNoteVisibleWithTags {
                    id: r.id,
                    title: r.title,
                    page_number: r.page_number,
                    text: r.text,
                    date: r.date,
                    created_at: r.created_at,
                    updated_at: r.updated_at,
                    tags: sort_map_into_tags_visible(&r.tags, &tags_with_order),
                }),
                thinking_note: None,
                kind: JournalKind::ReadingNote,
                sort_key: r.date,
            })
            .collect::<VecDeque<_>>();
        let thinking_notes = thinking_notes
            .into_iter()
            .map(|t| JournalVisible {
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
                    tags: sort_map_into_tags_visible(&t.tags, &tags_with_order),
                }),
                kind: JournalKind::ThinkingNote,
                sort_key: t.resolved_at.unwrap_or(t.updated_at).date_naive(),
            })
            .collect::<VecDeque<_>>();

        let count = diaries.len() + reading_notes.len() + thinking_notes.len();
        let res = merge_sort_journals(diaries, reading_notes, thinking_notes, count);

        Ok(res)
    }

    async fn search(&self, query: SearchJournalsQuery) -> Result<Vec<JournalVisible>, JournalServiceError> {
        let SearchJournalsQuery { user_id, tag_ids, text_query } = query;
        let tag_ids = tag_ids.unwrap_or(vec![]);
        let text_query = text_query.unwrap_or(vec![]);

        let diaries = get_diaries(
            Condition::all()
                .add(diary::Column::UserId.eq(user_id))
                .add({
                    let mut text_cond = Condition::all();
                    for text in text_query.iter() {
                        text_cond = text_cond.add(diary::Column::Text.contains(text));
                    }
                    text_cond
                })
                .add_option((tag_ids.len() > 0).then_some(diaries_tags::Column::TagId.is_in(tag_ids.clone()))),
            self.db,
        )
        .await?;
        let reading_notes = get_reading_notes(
            Condition::all()
                .add(reading_note::Column::UserId.eq(user_id))
                .add({
                    let mut text_cond = Condition::all();
                    for text in text_query.iter() {
                        text_cond = text_cond.add(
                            Condition::any()
                                .add(reading_note::Column::Title.contains(text))
                                .add(reading_note::Column::Text.contains(text)),
                        );
                    }
                    text_cond
                })
                .add_option(
                    (tag_ids.len() > 0).then_some(reading_notes_tags::Column::TagId.is_in(tag_ids.clone())),
                ),
            self.db,
        )
        .await?;
        let thinking_notes = get_thinking_notes(
            Condition::all()
                .add(thinking_note::Column::UserId.eq(user_id))
                .add({
                    let mut text_cond = Condition::all();
                    for text in text_query.iter() {
                        text_cond = text_cond.add(
                            Condition::any()
                                .add(thinking_note::Column::Question.contains(text))
                                .add(thinking_note::Column::Thought.contains(text))
                                .add(thinking_note::Column::Answer.contains(text)),
                        );
                    }
                    text_cond
                })
                .add_option(
                    (tag_ids.len() > 0).then_some(thinking_note_tags::Column::TagId.is_in(tag_ids.clone())),
                ),
            self.db,
        )
        .await?;

        let tags_with_order = get_tags(user_id, self.db).await?;
        let diaries = diaries
            .into_iter()
            .map(|d| JournalVisible {
                diary: Some(DiaryVisibleWithTags {
                    id: d.id,
                    text: d.text,
                    date: d.date,
                    tags: sort_map_into_tags_visible(&d.tags, &tags_with_order),
                }),
                reading_note: None,
                thinking_note: None,
                kind: JournalKind::Diary,
                sort_key: d.date,
            })
            .collect::<VecDeque<_>>();
        let reading_notes = reading_notes
            .into_iter()
            .map(|r| JournalVisible {
                diary: None,
                reading_note: Some(ReadingNoteVisibleWithTags {
                    id: r.id,
                    title: r.title,
                    page_number: r.page_number,
                    text: r.text,
                    date: r.date,
                    created_at: r.created_at,
                    updated_at: r.updated_at,
                    tags: sort_map_into_tags_visible(&r.tags, &tags_with_order),
                }),
                thinking_note: None,
                kind: JournalKind::ReadingNote,
                sort_key: r.date,
            })
            .collect::<VecDeque<_>>();
        let thinking_notes = thinking_notes
            .into_iter()
            .map(|t| JournalVisible {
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
                    tags: sort_map_into_tags_visible(&t.tags, &tags_with_order),
                }),
                kind: JournalKind::ThinkingNote,
                sort_key: t.resolved_at.unwrap_or(t.updated_at).date_naive(),
            })
            .collect::<VecDeque<_>>();

        let count = diaries.len() + reading_notes.len() + thinking_notes.len();
        let res = merge_sort_journals(diaries, reading_notes, thinking_notes, count);

        Ok(res)
    }
}

async fn get_diaries(
    filter_condition: impl IntoCondition,
    db: &impl ConnectionTrait,
) -> Result<Vec<diary::ModelEx>, JournalServiceError> {
    let diaries = diary::Entity::load()
        .with(tag::Entity)
        .filter(
            diary::Column::Id.in_subquery(
                diary::Entity::find()
                    .join_rev(LeftJoin, diaries_tags::Relation::Diary.def())
                    .select_only()
                    .column(diary::Column::Id)
                    .filter(filter_condition)
                    .into_query(),
            ),
        )
        .order_by_desc(diary::Column::Date)
        .order_by_desc(diary::Column::Id)
        .all(db)
        .await?;

    Ok(diaries)
}
async fn get_reading_notes(
    filter_condition: impl IntoCondition,
    db: &impl ConnectionTrait,
) -> Result<Vec<reading_note::ModelEx>, JournalServiceError> {
    let reading_notes = reading_note::Entity::load()
        .with(tag::Entity)
        .filter(
            reading_note::Column::Id.in_subquery(
                reading_note::Entity::find()
                    .join_rev(LeftJoin, reading_notes_tags::Relation::ReadingNote.def())
                    .select_only()
                    .column(reading_note::Column::Id)
                    .filter(filter_condition)
                    .into_query(),
            ),
        )
        .order_by_desc(reading_note::Column::Date)
        .order_by_desc(reading_note::Column::Id)
        .all(db)
        .await?;

    Ok(reading_notes)
}
async fn get_thinking_notes(
    filter_condition: impl IntoCondition,
    db: &impl ConnectionTrait,
) -> Result<Vec<thinking_note::ModelEx>, JournalServiceError> {
    let thinking_notes = thinking_note::Entity::load()
        .with(tag::Entity)
        .filter(
            thinking_note::Column::Id.in_subquery(
                thinking_note::Entity::find()
                    .join_rev(LeftJoin, thinking_note_tags::Relation::ThinkingNote.def())
                    .select_only()
                    .column(thinking_note::Column::Id)
                    .filter(filter_condition)
                    .into_query(),
            ),
        )
        .order_by_desc(thinking_note::Column::ResolvedAt)
        .order_by_desc(thinking_note::Column::UpdatedAt)
        .all(db)
        .await?;

    Ok(thinking_notes)
}

struct TagWithOrder {
    tag: TagVisible,
    order: usize,
}

async fn get_tags(
    user_id: Uuid,
    db: &impl ConnectionTrait,
) -> Result<HashMap<Uuid, TagWithOrder>, JournalServiceError> {
    let mut tags = tag::Entity::load()
        .with(ambition::Entity)
        .with(direction::Entity)
        .with(action::Entity)
        .filter(tag::Column::UserId.eq(user_id))
        .all(db)
        .await?;

    // TODO: sea_ormの#3213がリリースされたら、クエリでorderできる
    tags.sort_by_key(|tag| match tag.r#type {
        TagType::Ambition => tag
            .ambition
            .clone()
            .into_option()
            .and_then(|ambition| Some(ambition.created_at))
            .unwrap_or(tag.created_at),
        TagType::Direction => tag
            .direction
            .clone()
            .into_option()
            .and_then(|direction| Some(direction.created_at))
            .unwrap_or(tag.created_at),
        TagType::Action => tag
            .action_item
            .clone()
            .into_option()
            .and_then(|action| Some(action.created_at))
            .unwrap_or(tag.created_at),
        TagType::Plain => tag.created_at,
    });
    tags.sort_by_key(|tag| tag.r#type);

    Ok(tags
        .into_iter()
        .enumerate()
        .fold(HashMap::new(), |mut acc, (order, tag)| {
            acc.entry(tag.id).or_insert(TagWithOrder {
                tag: TagVisible {
                    id: tag.id,
                    name: match tag.r#type {
                        TagType::Ambition => tag
                            .ambition
                            .into_option()
                            .and_then(|ambition| Some(ambition.name))
                            .unwrap_or(String::default()),
                        TagType::Direction => tag
                            .direction
                            .into_option()
                            .and_then(|direction| Some(direction.name))
                            .unwrap_or(String::default()),
                        TagType::Action => tag
                            .action_item
                            .into_option()
                            .and_then(|action| Some(action.name))
                            .unwrap_or(String::default()),
                        TagType::Plain => tag.name.unwrap_or(String::default()),
                    },
                    r#type: tag.r#type,
                    created_at: tag.created_at,
                },
                order,
            });
            acc
        }))
}

fn sort_map_into_tags_visible(
    tags: &HasMany<tag::Entity>,
    tags_with_order: &HashMap<Uuid, TagWithOrder>,
) -> Vec<TagVisible> {
    let mut tags = tags
        .iter()
        .map(|t| tags_with_order.get(&t.id))
        .filter(|t| t.is_some())
        .map(|t| t.unwrap())
        .collect::<Vec<_>>();
    tags.sort_by_key(|t| t.order);
    tags.iter().map(|t| t.tag.clone()).collect()
}

fn merge_sort_journals(
    mut diaries: VecDeque<JournalVisible>,
    mut reading_notes: VecDeque<JournalVisible>,
    mut thinking_notes: VecDeque<JournalVisible>,
    total_count: usize,
) -> Vec<JournalVisible> {
    let mut res = vec![];

    let mut first_thinking_note_is_unresolved = thinking_notes
        .front()
        .is_some_and(|t| t.thinking_note.as_ref().unwrap().resolved_at.is_none());

    for _ in 0..total_count {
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

    res
}

fn get_newer<'a>(
    a: &'a mut VecDeque<JournalVisible>,
    b: &'a mut VecDeque<JournalVisible>,
) -> &'a mut VecDeque<JournalVisible> {
    if a.front().unwrap().sort_key >= b.front().unwrap().sort_key {
        a
    } else {
        b
    }
}
