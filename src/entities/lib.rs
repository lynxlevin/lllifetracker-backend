use serde::{Deserialize, Serialize};

pub mod prelude;

pub mod action;
pub mod action_goal;
pub mod action_track;
pub mod ambition;
pub mod diaries_tags;
pub mod diary;
pub mod direction;
pub mod direction_category;
pub mod reading_note;
pub mod reading_notes_tags;
pub mod tag;
pub mod thinking_note;
pub mod thinking_note_tags;
pub mod user;

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub enum JournalKind {
    Diary,
    ReadingNote,
    ThinkingNote,
}

