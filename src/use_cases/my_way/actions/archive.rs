use domain_services::action_service::{
    ActionArchiveParams, ActionService, ActionServiceError, ActionServiceMutation,
};
use thiserror::Error;
use uuid::Uuid;

use crate::my_way::actions::types::ActionVisible;
use db_adapters::user_adapter::Model as UserModel;

#[derive(Debug, Error)]
pub enum ArchiveActionError {
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ActionServiceError> for ArchiveActionError {
    fn from(e: ActionServiceError) -> Self {
        match e {
            ActionServiceError::ActionNotFound() => Self::NotFound(e.to_string()),
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        action_id = action_id.to_string(),
    ),
    skip_all
)]
pub async fn archive_action<'a>(
    user: UserModel,
    action_id: Uuid,
    action_service: ActionService<'a>,
) -> Result<ActionVisible, ArchiveActionError> {
    let action = action_service.archive(ActionArchiveParams { user, action_id }).await?;

    Ok(ActionVisible {
        id: action.id,
        name: action.name,
        discipline: action.discipline,
        memo: action.memo,
        color: action.color,
        track_type: action.track_type,
        archived: action.archived,
        created_at: action.created_at,
        updated_at: action.updated_at,
    })
}
