use db_adapters::user_adapter::Model as UserModel;
use domain_services::direction_service::{
    DirectionService, DirectionServiceError, DirectionServiceMutation, DirectionUpdateParams,
};
use domain_services::Db;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::my_way::directions::types::DirectionVisible;

#[derive(Debug, Error)]
pub enum UpdateDirectionError {
    #[error("{0}")]
    NotFoundError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DirectionServiceError> for UpdateDirectionError {
    fn from(e: DirectionServiceError) -> Self {
        match e {
            DirectionServiceError::DirectionNotFound() => Self::NotFoundError(e.to_string()),
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[derive(Deserialize, Debug, Serialize)]
pub struct DirectionUpdateRequest {
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
}
impl DirectionUpdateRequest {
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
        direction_id = direction_id.to_string(),
        params = params.to_string(),
    ),
    skip_all
)]
pub async fn update_direction<'a>(
    user: UserModel,
    params: DirectionUpdateRequest,
    direction_id: Uuid,
    db: &Db,
) -> Result<DirectionVisible, UpdateDirectionError> {
    let DirectionUpdateRequest { name, description, category_id } = params;
    let direction_service = DirectionService::init(db);
    let direction = direction_service
        .update(DirectionUpdateParams { name, description, category_id, user_id: user.id, direction_id })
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
