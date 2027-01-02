use db_adapters::user_adapter::Model as UserModel;
use domain_services::direction_service::{
    DirectionCreateParams, DirectionService, DirectionServiceError, DirectionServiceMutation,
};
use domain_services::Db;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::my_way::directions::types::DirectionVisible;

#[derive(Debug, Error)]
pub enum CreateDirectionError {
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DirectionServiceError> for CreateDirectionError {
    fn from(e: DirectionServiceError) -> Self {
        match e {
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[derive(Deserialize, Debug, Serialize)]
pub struct DirectionCreateRequest {
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
}
impl DirectionCreateRequest {
    fn to_string(&self) -> String {
        let Self { name, description, category_id } = self;
        let description = match description {
            Some(description) => description,
            None => "None",
        };
        let category_id = match category_id {
            Some(category_id) => &category_id.to_string(),
            None => "None",
        };
        format!("name={name}, description={description}, category_id={category_id}",)
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        params = params.to_string(),
    ),
    skip_all
)]
pub async fn create_direction<'a>(
    user: UserModel,
    params: DirectionCreateRequest,
    db: &Db,
) -> Result<DirectionVisible, CreateDirectionError> {
    let DirectionCreateRequest { name, description, category_id } = params;
    let direction_service = DirectionService::init(db);
    let direction = direction_service
        .create(DirectionCreateParams { name, description, category_id, user_id: user.id })
        .await?;

    Ok(DirectionVisible {
        id: direction.id,
        name: direction.name,
        description: direction.description,
        category_id: direction.category_id,
        archived: direction.archived,
        display_type: direction.display_type,
        created_at: direction.created_at,
        updated_at: direction.updated_at,
    })
}
