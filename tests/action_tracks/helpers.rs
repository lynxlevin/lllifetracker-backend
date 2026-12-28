use entities::action_track;
use use_cases::my_way::action_tracks::types::ActionTrackVisible;

pub trait IntoActionTrackResponse {
    fn into_action_track_visible(self) -> ActionTrackVisible;
}

impl IntoActionTrackResponse for action_track::Model {
    fn into_action_track_visible(self) -> ActionTrackVisible {
        (&self).into_action_track_visible()
    }
}
impl IntoActionTrackResponse for &action_track::Model {
    fn into_action_track_visible(self) -> ActionTrackVisible {
        ActionTrackVisible {
            id: self.id,
            action_id: self.action_id,
            started_at: self.started_at,
            ended_at: self.ended_at,
            duration: self.duration,
        }
    }
}
