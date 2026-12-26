use crate::my_way::actions::types::{ActionCreateRequest, ActionVisible};
use domain_services::action_service::{
    ActionCreateParams, ActionService, ActionServiceError, ActionServiceMutation,
};
use db_adapters::user_adapter::Model as UserModel;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CreateActionError {
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ActionServiceError> for CreateActionError {
    fn from(e: ActionServiceError) -> Self {
        match e {
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        params.name.len = params.name.len(),
        params.discipline.is_some = params.discipline.is_some(),
        params.memo.is_some = params.memo.is_some(),
        params.track_type = params.track_type.to_string(),
    ),
    skip_all
)]
pub async fn create_action<'a>(
    user: UserModel,
    params: ActionCreateRequest,
    action_service: ActionService<'a>,
) -> Result<ActionVisible, CreateActionError> {
    let action = action_service
        .create(ActionCreateParams {
            name: params.name.clone(),
            discipline: params.discipline.clone(),
            memo: params.memo.clone(),
            color: params.color.clone(),
            track_type: params.track_type.clone(),
            user_id: user.id,
        })
        .await?;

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
