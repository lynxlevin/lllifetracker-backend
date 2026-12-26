use chrono::{DateTime, FixedOffset};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct AmbitionVisible {
    pub id: uuid::Uuid,
    pub name: String,
    pub description: Option<String>,
    pub archived: bool,
    pub created_at: DateTime<FixedOffset>,
    pub updated_at: DateTime<FixedOffset>,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct AmbitionCreateRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct AmbitionUpdateRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct AmbitionBulkUpdateOrderingRequest {
    pub ordering: Vec<uuid::Uuid>,
}
