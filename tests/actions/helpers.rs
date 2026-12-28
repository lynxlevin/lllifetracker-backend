use entities::action;
use use_cases::my_way::actions::types::ActionVisible;

pub trait IntoActionResponse {
    fn into_action_visible(self) -> ActionVisible;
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
}
