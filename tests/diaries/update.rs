use actix_web::{
    http,
    test::{self, TestRequest},
    HttpMessage,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DbErr, DeriveColumn, EntityTrait, EnumIter, QueryFilter, QuerySelect,
};
use use_cases::journal::diaries::types::{DiaryUpdateRequest, DiaryVisible};
use uuid::Uuid;

use crate::{diaries::helpers::IntoDiaryResponse, utils::Connections};

use super::super::utils::init_app;
use common::factory::{self, *};
use entities::{diaries_tags, diary};

fn get_client() -> TestRequest {
    test::TestRequest::put()
}
fn get_uri(diary_id: Uuid) -> String {
    format!("/api/diaries/{diary_id}")
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveColumn)]
enum QueryAs {
    TagId,
}

#[actix_web::test]
async fn happy_path() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let diary = factory::diary(user.id).insert(&db.db).await?;
    let (_, tag) = factory::ambition(user.id).insert_with_tag(&db).await?;
    let form = DiaryUpdateRequest {
        text: Some("New text".to_string()),
        date: chrono::NaiveDate::from_ymd_opt(2024, 11, 3).unwrap(),
        tag_ids: vec![tag.id],
    };

    let req = get_client().uri(&get_uri(diary.id)).set_json(&form).to_request();
    req.extensions_mut().insert(user.clone());

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::OK);

    let res: DiaryVisible = test::read_body_json(res).await;
    assert_eq!(res.text, form.text.clone());
    assert_eq!(res.date, form.date);

    let diary_in_db = diary::Entity::find_by_id(res.id).one(&db.db).await?.unwrap();
    assert_eq!(diary_in_db.user_id, user.id);
    assert_eq!(diary_in_db.into_diary_visible(), res);

    let linked_tag_ids: Vec<uuid::Uuid> = diaries_tags::Entity::find()
        .column_as(diaries_tags::Column::TagId, QueryAs::TagId)
        .filter(diaries_tags::Column::DiaryId.eq(res.id))
        .into_values::<_, QueryAs>()
        .all(&db.db)
        .await?;
    assert_eq!(linked_tag_ids.len(), 1);
    assert!(linked_tag_ids.contains(&tag.id));

    Ok(())
}

#[actix_web::test]
async fn not_found_if_invalid_id() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;

    let req = get_client()
        .uri(&get_uri(Uuid::now_v7()))
        .set_json(DiaryUpdateRequest { text: None, date: chrono::Utc::now().date_naive(), tag_ids: vec![] })
        .to_request();
    req.extensions_mut().insert(user.clone());

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::NOT_FOUND);

    Ok(())
}

#[actix_web::test]
async fn unauthorized_if_not_logged_in() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let diary = factory::diary(user.id).insert(&db.db).await?;

    let req = get_client()
        .uri(&get_uri(diary.id))
        .set_json(DiaryUpdateRequest { text: diary.text, date: diary.date, tag_ids: vec![] })
        .to_request();

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}

#[actix_web::test]
async fn ignore_unrelated_tag_ids() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let [user, other] = factory::get_users(&db).await?;
    let diary = factory::diary(user.id).insert(&db.db).await?;
    let (_, other_tag) = factory::action(other.id).insert_with_tag(&db).await?;
    let false_tag_id = Uuid::now_v7();

    let form = DiaryUpdateRequest {
        text: None,
        date: chrono::NaiveDate::from_ymd_opt(2024, 11, 3).unwrap(),
        tag_ids: vec![other_tag.id, false_tag_id],
    };

    let req = get_client().uri(&get_uri(diary.id)).set_json(&form).to_request();
    req.extensions_mut().insert(user.clone());

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::OK);

    let res: DiaryVisible = test::read_body_json(res).await;
    assert_eq!(res.text, None);
    assert_eq!(res.date, form.date);

    let diary_in_db = diary::Entity::find_by_id(res.id).one(&db.db).await?.unwrap();
    assert_eq!(diary_in_db.user_id, user.id);
    assert_eq!(diary_in_db.into_diary_visible(), res);

    let linked_tag_ids: Vec<uuid::Uuid> = diaries_tags::Entity::find()
        .column_as(diaries_tags::Column::TagId, QueryAs::TagId)
        .filter(diaries_tags::Column::DiaryId.eq(res.id))
        .into_values::<_, QueryAs>()
        .all(&db.db)
        .await?;
    assert_eq!(linked_tag_ids.len(), 0);

    Ok(())
}
