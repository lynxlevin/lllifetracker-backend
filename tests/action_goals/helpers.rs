use entities::action_goal;
use use_cases::my_way::action_goals::types::ActionGoalVisible;

pub trait IntoActionGoalResponse {
    fn into_action_goal_visible(self) -> ActionGoalVisible;
}

impl IntoActionGoalResponse for action_goal::Model {
    fn into_action_goal_visible(self) -> ActionGoalVisible {
        ActionGoalVisible {
            id: self.id,
            from_date: self.from_date,
            to_date: self.to_date,
            duration_seconds: self.duration_seconds,
            count: self.count,
        }
    }
}
