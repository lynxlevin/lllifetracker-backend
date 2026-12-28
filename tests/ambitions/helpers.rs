use entities::ambition;
use use_cases::my_way::ambitions::types::AmbitionVisible;

pub trait IntoAmbitionResponse {
    fn into_ambition_visible(self) -> AmbitionVisible;
}

impl IntoAmbitionResponse for ambition::Model {
    fn into_ambition_visible(self) -> AmbitionVisible {
        (&self).into_ambition_visible()
    }
}
impl IntoAmbitionResponse for &ambition::Model {
    fn into_ambition_visible(self) -> AmbitionVisible {
        AmbitionVisible {
            id: self.id,
            name: self.name.clone(),
            description: self.description.clone(),
            archived: self.archived,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}
