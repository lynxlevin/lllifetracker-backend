use actix_web::{
    http,
    test::{self, TestRequest},
    HttpMessage,
};
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DbErr, DeriveColumn, EntityTrait, EnumIter, QueryFilter, QuerySelect,
};
use use_cases::journal::diaries::types::{DiaryCreateRequest, DiaryVisible};
use uuid::Uuid;

use crate::{diaries::helpers::IntoDiaryResponse, utils::Connections};

use super::super::utils::init_app;
use common::factory::{self, *};
use entities::{diaries_tags, diary};

const URI: &str = "/api/diaries";
fn get_client() -> TestRequest {
    test::TestRequest::post()
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveColumn)]
enum QueryAs {
    TagId,
}

#[actix_web::test]
async fn happy_path() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let (_, tag_0) = factory::action(user.id)
        .name("action_0".to_string())
        .insert_with_tag(&db)
        .await?;
    let (_, tag_1) = factory::action(user.id)
        .name("action_1".to_string())
        .insert_with_tag(&db)
        .await?;

    let diary_text = Some("This is a new diary for testing create method.".to_string());
    let today = chrono::Utc::now().date_naive();
    let req = get_client()
        .uri(URI)
        .set_json(DiaryCreateRequest { text: diary_text.clone(), date: today, tag_ids: vec![tag_0.id, tag_1.id] })
        .to_request();
    req.extensions_mut().insert(user.clone());

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::CREATED);

    let res: DiaryVisible = test::read_body_json(res).await;
    assert_eq!(res.text, diary_text.clone());
    assert_eq!(res.date, today);

    let diary_in_db = diary::Entity::find_by_id(res.id).one(&db.db).await?.unwrap();
    assert_eq!(diary_in_db.user_id, user.id);
    assert_eq!(diary_in_db.into_diary_visible(), res);

    let linked_tag_ids: Vec<uuid::Uuid> = diaries_tags::Entity::find()
        .column_as(diaries_tags::Column::TagId, QueryAs::TagId)
        .filter(diaries_tags::Column::DiaryId.eq(res.id))
        .into_values::<_, QueryAs>()
        .all(&db.db)
        .await?;
    assert_eq!(linked_tag_ids.len(), 2);
    assert!(linked_tag_ids.contains(&tag_0.id));
    assert!(linked_tag_ids.contains(&tag_1.id));

    Ok(())
}

#[actix_web::test]
async fn unauthorized_if_not_logged_in() -> Result<(), DbErr> {
    let Connections { app, .. } = init_app().await?;

    let req = get_client()
        .uri(URI)
        .set_json(DiaryCreateRequest { text: None, date: chrono::Utc::now().date_naive(), tag_ids: vec![] })
        .to_request();

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}

#[actix_web::test]
async fn ignore_unrelated_tag_ids() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let [user, other] = factory::get_users(&db).await?;
    let (_, other_tag) = factory::action(other.id).insert_with_tag(&db).await?;
    let false_tag_id = Uuid::now_v7();

    let today = chrono::Utc::now().date_naive();
    let req = get_client()
        .uri(URI)
        .set_json(DiaryCreateRequest {
            text: None,
            date: Utc::now().date_naive(),
            tag_ids: vec![other_tag.id, false_tag_id],
        })
        .to_request();
    req.extensions_mut().insert(user.clone());

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::CREATED);

    let res: DiaryVisible = test::read_body_json(res).await;
    assert_eq!(res.text, None);
    assert_eq!(res.date, today);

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
