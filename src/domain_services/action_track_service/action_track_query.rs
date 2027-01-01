use std::future::Future;

use chrono::{DateTime, Datelike, Duration, FixedOffset, NaiveDate, Utc};
use entities::{
    action,
    action_track::{Column, Entity, Model, Relation},
    user::TimezoneEnum,
};
use sea_orm::{
    ColumnTrait, Condition, EntityTrait, JoinType::LeftJoin, QueryFilter, QueryOrder, QuerySelect, RelationTrait,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::action_track_service::{ActionTrackService, ActionTrackServiceError};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ActionTrackListParams {
    pub active_only: Option<bool>,
    pub started_at_gte: Option<DateTime<FixedOffset>>,
    pub started_at_lte: Option<DateTime<FixedOffset>>,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ActionTrackAggregateParams {
    pub started_at_gte: Option<DateTime<FixedOffset>>,
    pub started_at_lte: Option<DateTime<FixedOffset>>,
    pub dates: Option<Vec<NaiveDate>>,
}
#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct ActionTrackAggregateResponse {
    pub durations_by_action: Vec<ActionTrackAggregateDuration>,
}
#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct ActionTrackAggregateDuration {
    pub action_id: uuid::Uuid,
    pub duration: i64,
    pub count: i64,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ActionTrackAggregateByDateParams {
    pub started_at_gte: DateTime<FixedOffset>,
    pub started_at_lte: DateTime<FixedOffset>,
}
#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct ActionTrackAggregateByDateResponseItem {
    pub date: u32,
    pub aggregation: Vec<ActionTrackAggregateDuration>,
}
pub trait ActionTrackServiceQuery {
    fn list(
        &self,
        user_id: Uuid,
        params: ActionTrackListParams,
    ) -> impl Future<Output = Result<Vec<Model>, ActionTrackServiceError>>;
    fn aggregate(
        &self,
        user_id: Uuid,
        user_timezone: TimezoneEnum,
        params: ActionTrackAggregateParams,
    ) -> impl Future<Output = Result<ActionTrackAggregateResponse, ActionTrackServiceError>>;
    fn aggregate_by_date(
        &self,
        user_id: Uuid,
        user_timezone: TimezoneEnum,
        params: ActionTrackAggregateByDateParams,
    ) -> impl Future<Output = Result<Vec<ActionTrackAggregateByDateResponseItem>, ActionTrackServiceError>>;
}

impl ActionTrackServiceQuery for ActionTrackService<'_> {
    async fn list(
        &self,
        user_id: Uuid,
        params: ActionTrackListParams,
    ) -> Result<Vec<Model>, ActionTrackServiceError> {
        let ActionTrackListParams { active_only, started_at_gte, started_at_lte } = params;
        let action_tracks = Entity::find()
            .join(LeftJoin, Relation::Action.def())
            .filter(
                Condition::all()
                    .add(Column::UserId.eq(user_id))
                    .add(action::Column::Archived.eq(false))
                    .add_option(
                        active_only.and_then(|active_only| active_only.then_some(Column::EndedAt.is_null())),
                    )
                    .add_option(
                        started_at_gte.and_then(|started_at_gte| Some(Column::StartedAt.gte(started_at_gte))),
                    )
                    .add_option(
                        started_at_lte.and_then(|started_at_lte| Some(Column::StartedAt.lte(started_at_lte))),
                    ),
            )
            .order_by_desc(Column::StartedAt)
            .all(self.db)
            .await?;

        Ok(action_tracks)
    }

    async fn aggregate(
        &self,
        user_id: Uuid,
        user_timezone: TimezoneEnum,
        params: ActionTrackAggregateParams,
    ) -> Result<ActionTrackAggregateResponse, ActionTrackServiceError> {
        let ActionTrackAggregateParams { started_at_gte, started_at_lte, dates } = params;
        let action_tracks = Entity::find()
            .join(LeftJoin, Relation::Action.def())
            .filter(
                Condition::all()
                    .add(Column::UserId.eq(user_id))
                    .add(action::Column::Archived.eq(false))
                    .add(Column::EndedAt.is_not_null())
                    .add_option(
                        started_at_gte.and_then(|started_at_gte| Some(Column::StartedAt.gte(started_at_gte))),
                    )
                    .add_option(
                        started_at_lte.and_then(|started_at_lte| Some(Column::StartedAt.lte(started_at_lte))),
                    )
                    .add_option(dates.and_then(|dates| {
                        let mut cond = Condition::any();
                        for date in dates {
                            let (start, end) = get_date_start_end_in_utc(date, &user_timezone);
                            cond = cond.add(Column::StartedAt.between(start, end))
                        }
                        Some(cond)
                    })),
            )
            .order_by_asc(Column::ActionId)
            .order_by_desc(Column::StartedAt)
            .all(self.db)
            .await?;

        let duration: Vec<ActionTrackAggregateDuration> =
            action_tracks.into_iter().fold(vec![], |mut duration, track| {
                if duration.is_empty() || duration.last().unwrap().action_id != track.action_id {
                    duration.push(ActionTrackAggregateDuration {
                        action_id: track.action_id,
                        duration: track.duration.unwrap_or(0),
                        count: 1,
                    });
                } else {
                    duration.last_mut().unwrap().duration += track.duration.unwrap_or(0);
                    duration.last_mut().unwrap().count += 1;
                }
                duration
            });
        Ok(ActionTrackAggregateResponse { durations_by_action: duration })
    }

    async fn aggregate_by_date(
        &self,
        user_id: Uuid,
        user_timezone: TimezoneEnum,
        params: ActionTrackAggregateByDateParams,
    ) -> Result<Vec<ActionTrackAggregateByDateResponseItem>, ActionTrackServiceError> {
        let action_tracks = Entity::find()
            .filter(Column::UserId.eq(user_id))
            .join(LeftJoin, Relation::Action.def())
            .filter(action::Column::Archived.eq(false))
            .filter(Column::EndedAt.is_not_null())
            .filter(Column::StartedAt.gte(params.started_at_gte))
            .filter(Column::StartedAt.lte(params.started_at_lte))
            .order_by_desc(Column::StartedAt)
            .order_by_asc(Column::ActionId)
            .all(self.db)
            .await?;

        let res: Vec<ActionTrackAggregateByDateResponseItem> =
            action_tracks.into_iter().fold(vec![], |mut acc, track| {
                let date = user_timezone.convert_utc(track.started_at.to_utc()).day();
                if acc.is_empty() || acc.last().unwrap().date != date {
                    acc.push(ActionTrackAggregateByDateResponseItem {
                        date,
                        aggregation: vec![ActionTrackAggregateDuration {
                            action_id: track.action_id,
                            duration: track.duration.unwrap(),
                            count: 1,
                        }],
                    })
                } else {
                    let item = acc.last_mut().unwrap();
                    match item.aggregation.iter_mut().find(|agg| agg.action_id == track.action_id) {
                        Some(agg_item) => {
                            agg_item.duration += track.duration.unwrap();
                            agg_item.count += 1;
                        }
                        None => item.aggregation.push(ActionTrackAggregateDuration {
                            action_id: track.action_id,
                            duration: track.duration.unwrap(),
                            count: 1,
                        }),
                    }
                }
                acc
            });

        Ok(res)
    }
}

fn get_date_start_end_in_utc(date: NaiveDate, user_timezone: &TimezoneEnum) -> (DateTime<Utc>, DateTime<Utc>) {
    let utc_start = date.and_hms_micro_opt(0, 0, 0, 0).unwrap().and_utc();
    let utc_end = date.and_hms_micro_opt(23, 59, 59, 999999).unwrap().and_utc();
    match user_timezone {
        TimezoneEnum::AsiaTokyo => (utc_start - Duration::hours(9), utc_end - Duration::hours(9)),
        TimezoneEnum::Utc => (utc_start, utc_end),
    }
}
