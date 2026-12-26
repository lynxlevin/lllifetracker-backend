use chrono::{DateTime, FixedOffset};
pub use domain_services::action_track_service::{
    ActionTrackAggregateByDateResponseItem, ActionTrackAggregateDuration, ActionTrackAggregateResponse,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct ActionTrackVisible {
    pub id: uuid::Uuid,
    pub action_id: uuid::Uuid,
    pub started_at: chrono::DateTime<chrono::FixedOffset>,
    pub ended_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub duration: Option<i64>,
}

#[derive(Deserialize, Debug)]
pub struct ActionTrackListQuery {
    pub active_only: Option<bool>,
    pub started_at_gte: Option<DateTime<FixedOffset>>,
    pub started_at_lte: Option<DateTime<FixedOffset>>,
}

#[derive(Deserialize, Debug)]
pub struct ActionTrackAggregationQuery {
    pub started_at_gte: Option<DateTime<FixedOffset>>,
    pub started_at_lte: Option<DateTime<FixedOffset>>,
    // NOTE: multiple yyyymmdd strings connected with "," (example: ?dates=20250601,20250625)
    pub dates: Option<String>,
}
#[derive(Deserialize, Debug)]
pub struct ActionTrackAggregationDailyQuery {
    pub year_month: String,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct ActionTrackCreateRequest {
    pub started_at: DateTime<FixedOffset>,
    pub action_id: uuid::Uuid,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct ActionTrackUpdateRequest {
    pub action_id: uuid::Uuid,
    pub started_at: DateTime<FixedOffset>,
    pub ended_at: Option<DateTime<FixedOffset>>,
}
