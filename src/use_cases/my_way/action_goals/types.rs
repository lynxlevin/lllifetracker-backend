use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct ActionGoalVisible {
    pub id: Uuid,
    pub from_date: NaiveDate,
    pub to_date: Option<NaiveDate>,
    pub duration_seconds: Option<i32>,
    pub count: Option<i32>,
}

#[derive(Deserialize, Debug)]
pub struct ActionGoalRemoveQuery {
    pub action_id: Uuid,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct ActionGoalSetNewRequest {
    pub action_id: Uuid,
    pub duration_seconds: Option<i32>,
    pub count: Option<i32>,
}
