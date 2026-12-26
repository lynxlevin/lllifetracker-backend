use domain_services::action_track_service::{
    ActionTrackCreateParams, ActionTrackService, ActionTrackServiceError, ActionTrackServiceMutation,
};
use thiserror::Error;

use crate::my_way::action_tracks::types::{ActionTrackCreateRequest, ActionTrackVisible};
use db_adapters::user_adapter::Model as UserModel;

#[derive(Debug, Error)]
pub enum CreateActionTracksError {
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ActionTrackServiceError> for CreateActionTracksError {
    fn from(e: ActionTrackServiceError) -> Self {
        match e {
            ActionTrackServiceError::DuplicateCreation() => Self::ValidationError(e.to_string()),
            ActionTrackServiceError::ActionNotFound() => Self::NotFound(e.to_string()),
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        req.started_at = req.started_at.to_string(),
        req.action_id = req.action_id.to_string(),
    ),
    skip_all
)]
pub async fn create_action_track<'a>(
    user: UserModel,
    req: ActionTrackCreateRequest,
    action_track_service: ActionTrackService<'a>,
) -> Result<ActionTrackVisible, CreateActionTracksError> {
    let action_track = action_track_service
        .create(ActionTrackCreateParams { user, action_id: req.action_id, started_at: req.started_at })
        .await?;

    Ok(ActionTrackVisible {
        id: action_track.id,
        action_id: action_track.action_id,
        started_at: action_track.started_at,
        ended_at: action_track.ended_at,
        duration: action_track.duration,
    })
}
