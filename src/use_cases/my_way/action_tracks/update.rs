use domain_services::action_track_service::{
    ActionTrackService, ActionTrackServiceError, ActionTrackServiceMutation, ActionTrackUpdateParams,
};
use thiserror::Error;
use uuid::Uuid;

use crate::my_way::action_tracks::types::{ActionTrackUpdateRequest, ActionTrackVisible};
use db_adapters::user_adapter::Model as UserModel;

#[derive(Debug, Error)]
pub enum UpdateActionTracksError {
    #[error("{0}")]
    ValidationError(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ActionTrackServiceError> for UpdateActionTracksError {
    fn from(e: ActionTrackServiceError) -> Self {
        match e {
            ActionTrackServiceError::DuplicateCreation() => Self::ValidationError(e.to_string()),
            ActionTrackServiceError::ActionTrackNotFound() => Self::NotFound(e.to_string()),
            ActionTrackServiceError::ActionNotFound() => Self::NotFound(e.to_string()),
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        action_track_id = action_track_id.to_string(),
        params.action_id = params.action_id.to_string(),
        params.started_at.is_some = params.started_at.to_string(),
        params.ended_at.is_some = params.ended_at.is_some(),
    ),
    skip_all
)]
pub async fn update_action_track<'a>(
    user: UserModel,
    params: ActionTrackUpdateRequest,
    action_track_id: Uuid,
    action_track_service: ActionTrackService<'a>,
) -> Result<ActionTrackVisible, UpdateActionTracksError> {
    let params = _parse_params(params)?;

    let action_track = action_track_service
        .update(ActionTrackUpdateParams {
            user,
            action_track_id: action_track_id,
            action_id: params.action_id,
            started_at: params.started_at,
            ended_at: params.ended_at,
        })
        .await?;

    Ok(ActionTrackVisible {
        id: action_track.id,
        action_id: action_track.action_id,
        started_at: action_track.started_at,
        ended_at: action_track.ended_at,
        duration: action_track.duration,
    })
}

fn _parse_params(params: ActionTrackUpdateRequest) -> Result<ActionTrackUpdateRequest, UpdateActionTracksError> {
    if params.ended_at.is_some_and(|ended_at| ended_at < params.started_at) {
        return Err(UpdateActionTracksError::ValidationError(
            "Ended_at must be later than started_at.".to_string(),
        ));
    }

    Ok(params)
}
