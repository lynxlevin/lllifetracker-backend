use crate::my_way::action_tracks::types::{ActionTrackListQuery, ActionTrackVisible};
use domain_services::action_track_service::{
    ActionTrackListParams, ActionTrackService, ActionTrackServiceError, ActionTrackServiceQuery,
};
use db_adapters::user_adapter::Model as UserModel;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ListActionTracksError {
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ActionTrackServiceError> for ListActionTracksError {
    fn from(e: ActionTrackServiceError) -> Self {
        Self::InternalServerError(e.to_string())
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        params.active_only = params.active_only,
        params.started_at_gte.is_some = params.started_at_gte.is_some(),
        params.started_at_lte.is_some = params.started_at_lte.is_some(),
    ),
    skip_all
)]
pub async fn list_action_tracks<'a>(
    user: UserModel,
    params: ActionTrackListQuery,
    action_track_service: ActionTrackService<'a>,
) -> Result<Vec<ActionTrackVisible>, ListActionTracksError> {
    let action_tracks = action_track_service
        .list(
            user.id,
            ActionTrackListParams {
                active_only: params.active_only,
                started_at_gte: params.started_at_gte,
                started_at_lte: params.started_at_lte,
            },
        )
        .await?;

    Ok(action_tracks
        .into_iter()
        .map(|action_track| ActionTrackVisible {
            id: action_track.id,
            action_id: action_track.action_id,
            started_at: action_track.started_at,
            ended_at: action_track.ended_at,
            duration: action_track.duration,
        })
        .collect::<Vec<_>>())
}
