use entities::{action, action_goal};
use use_cases::my_way::{
    action_goals::types::ActionGoalVisible,
    actions::types::{ActionVisible, ActionVisibleWithGoal},
};

pub trait IntoActionResponse {
    fn into_action_visible(self) -> ActionVisible;
    fn into_action_visible_with_goal(self, goal: Option<action_goal::Model>) -> ActionVisibleWithGoal;
}

impl IntoActionResponse for action::Model {
    fn into_action_visible(self) -> ActionVisible {
        ActionVisible {
            id: self.id,
            name: self.name,
            discipline: self.discipline,
            memo: self.memo,
            color: self.color,
            track_type: self.track_type,
            archived: self.archived,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }

    fn into_action_visible_with_goal(self, goal: Option<action_goal::Model>) -> ActionVisibleWithGoal {
        ActionVisibleWithGoal {
            id: self.id,
            name: self.name,
            discipline: self.discipline,
            memo: self.memo,
            color: self.color,
            track_type: self.track_type,
            archived: self.archived,
            goal: goal.and_then(|goal| {
                Some(ActionGoalVisible {
                    id: goal.id,
                    from_date: goal.from_date,
                    to_date: goal.to_date,
                    duration_seconds: goal.duration_seconds,
                    count: goal.count,
                })
            }),
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}
