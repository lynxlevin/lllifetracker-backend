use entities::direction;
use use_cases::my_way::directions::types::DirectionVisible;

pub trait IntoDirectionResponse {
    fn into_direction_visible(self) -> DirectionVisible;
}

impl IntoDirectionResponse for direction::Model {
    fn into_direction_visible(self) -> DirectionVisible {
        (&self).into_direction_visible()
    }
}
impl IntoDirectionResponse for &direction::Model {
    fn into_direction_visible(self) -> DirectionVisible {
        DirectionVisible {
            id: self.id,
            name: self.name.clone(),
            description: self.description.clone(),
            category_id: self.category_id,
            archived: self.archived,
            display_type: self.display_type,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}
