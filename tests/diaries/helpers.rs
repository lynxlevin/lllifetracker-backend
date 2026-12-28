use entities::diary;
use use_cases::journal::diaries::types::DiaryVisible;

pub trait IntoDiaryResponse {
    fn into_diary_visible(self) -> DiaryVisible;
}
impl IntoDiaryResponse for diary::Model {
    fn into_diary_visible(self) -> DiaryVisible {
        DiaryVisible { id: self.id, text: self.text, date: self.date }
    }
}
