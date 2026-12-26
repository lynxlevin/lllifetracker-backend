use chrono::{DateTime, FixedOffset};
use domain_services::action_service::ActionTrackType;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::my_way::action_goals::types::ActionGoalVisible;

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct ActionVisible {
    pub id: Uuid,
    pub name: String,
    pub discipline: Option<String>,
    pub memo: Option<String>,
    pub color: String,
    pub track_type: ActionTrackType,
    pub archived: bool,
    pub created_at: DateTime<FixedOffset>,
    pub updated_at: DateTime<FixedOffset>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct ActionVisibleWithGoal {
    pub id: Uuid,
    pub name: String,
    pub discipline: Option<String>,
    pub memo: Option<String>,
    pub color: String,
    pub track_type: ActionTrackType,
    pub archived: bool,
    pub goal: Option<ActionGoalVisible>,
    pub created_at: DateTime<FixedOffset>,
    pub updated_at: DateTime<FixedOffset>,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct ActionCreateRequest {
    pub name: String,
    pub discipline: Option<String>,
    pub memo: Option<String>,
    pub color: Option<String>,
    pub track_type: ActionTrackType,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct ActionUpdateRequest {
    pub name: String,
    pub discipline: Option<String>,
    pub memo: Option<String>,
    pub color: String,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct ActionBulkUpdateOrderRequest {
    pub ordering: Vec<uuid::Uuid>,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct ActionTrackTypeConversionRequest {
    pub track_type: ActionTrackType,
}
