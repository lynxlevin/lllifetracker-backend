use domain_services::action_track_service::{
    ActionTrackDeleteParams, ActionTrackService, ActionTrackServiceError, ActionTrackServiceMutation,
};
use thiserror::Error;
use uuid::Uuid;

use db_adapters::user_adapter::Model as UserModel;

#[derive(Debug, Error)]
pub enum DeleteActionTrackError {
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ActionTrackServiceError> for DeleteActionTrackError {
    fn from(e: ActionTrackServiceError) -> Self {
        match e {
            ActionTrackServiceError::ActionTrackNotFound() => Self::NotFound(e.to_string()),
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        action_track_id = action_track_id.to_string(),
    ),
    skip_all
)]
pub async fn delete_action_track<'a>(
    user: UserModel,
    action_track_id: Uuid,
    action_track_service: ActionTrackService<'a>,
) -> Result<(), DeleteActionTrackError> {
    action_track_service
        .delete(ActionTrackDeleteParams { user, action_track_id })
        .await?;

    Ok(())
}
