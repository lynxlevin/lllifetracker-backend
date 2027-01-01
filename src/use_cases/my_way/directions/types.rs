use chrono::{DateTime, FixedOffset};
use domain_services::direction_adapter::DisplayType;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct DirectionVisible {
    pub id: uuid::Uuid,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub archived: bool,
    pub display_type: DisplayType,
    pub created_at: DateTime<FixedOffset>,
    pub updated_at: DateTime<FixedOffset>,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct DirectionCreateRequest {
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct DirectionUpdateRequest {
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct DirectionBulkUpdateOrderingRequest {
    pub ordering: Vec<uuid::Uuid>,
}
