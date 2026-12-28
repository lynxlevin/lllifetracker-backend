use entities::direction_category;
use use_cases::my_way::direction_categories::types::DirectionCategoryVisible;

pub trait IntoDirectionCategoryResponse {
    fn into_direction_category_visible(self) -> DirectionCategoryVisible;
}

impl IntoDirectionCategoryResponse for direction_category::Model {
    fn into_direction_category_visible(self) -> DirectionCategoryVisible {
        DirectionCategoryVisible { id: self.id, name: self.name }
    }
}
