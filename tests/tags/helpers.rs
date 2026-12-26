use entities::tag;
use use_cases::tags::types::TagVisible;

pub trait IntoTagResponse {
    fn into_tag_visible(self, name: String) -> TagVisible;
}

impl IntoTagResponse for tag::Model {
    fn into_tag_visible(self, name: String) -> TagVisible {
        (&self).into_tag_visible(name)
    }
}
impl IntoTagResponse for &tag::Model {
    fn into_tag_visible(self, name: String) -> TagVisible {
        TagVisible { id: self.id, name, r#type: self.r#type.clone(), created_at: self.created_at }
    }
}
