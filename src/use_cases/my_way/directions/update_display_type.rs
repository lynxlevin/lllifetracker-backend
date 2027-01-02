use db_adapters::user_adapter::Model as UserModel;
use domain_services::direction_service::{
    DirectionService, DirectionServiceError, DirectionServiceMutation, DirectionUpdateDisplayTypeParams,
    DisplayType,
};
use domain_services::Db;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::my_way::directions::types::DirectionVisible;

#[derive(Debug, Error)]
pub enum UpdateDirectionDisplayTypeError {
    #[error("{0}")]
    NotFoundError(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DirectionServiceError> for UpdateDirectionDisplayTypeError {
    fn from(e: DirectionServiceError) -> Self {
        match e {
            DirectionServiceError::DirectionNotFound() => Self::NotFoundError(e.to_string()),
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[derive(Deserialize, Debug, Serialize)]
pub struct DirectionUpdateDisplayTypeRequest {
    pub display_type: DisplayType,
}
impl DirectionUpdateDisplayTypeRequest {
    fn to_string(&self) -> String {
        let Self { display_type } = self;
        format!("display_type={display_type}")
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
pub async fn update_direction_display_type<'a>(
    user: UserModel,
    params: DirectionUpdateDisplayTypeRequest,
    direction_id: Uuid,
    db: &Db,
) -> Result<DirectionVisible, UpdateDirectionDisplayTypeError> {
    let DirectionUpdateDisplayTypeRequest { display_type } = params;
    let direction_service = DirectionService::init(db);
    let direction = direction_service
        .update_display_type(DirectionUpdateDisplayTypeParams { display_type, user_id: user.id, direction_id })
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
