use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct DirectionCategoryVisible {
    pub id: uuid::Uuid,
    pub name: String,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct DirectionCategoryCreateRequest {
    pub name: String,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct DirectionCategoryUpdateRequest {
    pub name: String,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct DirectionCategoryBulkUpdateOrderingRequest {
    pub ordering: Vec<uuid::Uuid>,
}
