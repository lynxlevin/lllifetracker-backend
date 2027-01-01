use chrono::{DateTime, FixedOffset, Utc};
use entities::user::{ActiveModel, ActiveModelEx, Entity, Model, TimezoneEnum};
use sea_orm::{ActiveModelTrait, DbErr, EntityTrait, Set};

use crate::db::Db;

fn user_ex() -> ActiveModelEx {
    ActiveModel::builder()
        .set_first_name("Lynx")
        .set_last_name("Levin")
        .set_email(format!("{}@test.com", uuid::Uuid::now_v7().to_string()))
        .set_password("password".to_string())
        .set_timezone(TimezoneEnum::AsiaTokyo)
        .set_is_active(true)
}

pub async fn get_users(db: &Db) -> Result<[Model; 2], DbErr> {
    let user_0: ActiveModel = user_ex().set_first_name("user_0").into();
    let user_1: ActiveModel = user_ex().set_first_name("user_1").into();
    let users = Entity::insert_many([user_0, user_1])
        .exec_with_returning(&db.db)
        .await?;
    Ok(users.try_into().unwrap())
}

pub fn user() -> ActiveModel {
    let now = Utc::now();
    ActiveModel {
        id: Set(uuid::Uuid::now_v7()),
        email: Set(format!("{}@test.com", uuid::Uuid::now_v7().to_string())),
        password: Set("password".to_string()),
        first_name: Set("Lynx".to_string()),
        last_name: Set("Levin".to_string()),
        timezone: Set(TimezoneEnum::AsiaTokyo),
        is_active: Set(true),
        first_track_at: Set(None),
        created_at: Set(now.into()),
        updated_at: Set(now.into()),
    }
}

pub async fn create_user(db: &Db) -> Result<Model, DbErr> {
    user().insert(&db.db).await
}

pub trait UserFactory {
    fn is_active(self, is_active: bool) -> ActiveModel;
    fn password(self, hashed_password: &str) -> ActiveModel;
    fn first_track_at(self, first_track_at: Option<DateTime<FixedOffset>>) -> ActiveModel;
    fn timezone(self, timezone: TimezoneEnum) -> ActiveModel;
}

impl UserFactory for ActiveModel {
    fn is_active(mut self, is_active: bool) -> ActiveModel {
        self.is_active = Set(is_active);
        self
    }

    fn password(mut self, hashed_password: &str) -> ActiveModel {
        self.password = Set(hashed_password.to_string());
        self
    }

    fn first_track_at(mut self, first_track_at: Option<DateTime<FixedOffset>>) -> ActiveModel {
        self.first_track_at = Set(first_track_at);
        self
    }

    fn timezone(mut self, timezone: TimezoneEnum) -> ActiveModel {
        self.timezone = Set(timezone);
        self
    }
}
