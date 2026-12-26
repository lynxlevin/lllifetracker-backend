use crate::my_way::{action_goals::types::ActionGoalVisible, actions::types::ActionVisibleWithGoal};
use domain_services::action_service::{ActionService, ActionServiceError, ActionServiceQuery};
use db_adapters::user_adapter::Model as UserModel;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ListActionError {
    #[error("{0}")]
    InternalServerError(String),
}
impl From<ActionServiceError> for ListActionError {
    fn from(e: ActionServiceError) -> Self {
        match e {
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
    ),
    skip_all
)]
pub async fn list_actions<'a>(
    user: UserModel,
    action_service: ActionService<'a>,
) -> Result<Vec<ActionVisibleWithGoal>, ListActionError> {
    let actions = action_service.list(user.id).await?;

    Ok(actions
        .into_iter()
        .map(|(action, goal)| ActionVisibleWithGoal {
            id: action.id,
            name: action.name.clone(),
            discipline: action.discipline.clone(),
            memo: action.memo.clone(),
            color: action.color.clone(),
            track_type: action.track_type.clone(),
            archived: action.archived,
            goal: goal.and_then(|goal| {
                Some(ActionGoalVisible {
                    id: goal.id,
                    from_date: goal.from_date,
                    to_date: goal.to_date,
                    duration_seconds: goal.duration_seconds,
                    count: goal.count,
                })
            }),
            created_at: action.created_at,
            updated_at: action.updated_at,
        })
        .collect())
}
