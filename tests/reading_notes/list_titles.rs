use actix_web::{
    http,
    test::{self, TestRequest},
    HttpMessage,
};
use sea_orm::{ActiveModelTrait, DbErr};

use crate::utils::Connections;

use super::super::utils::init_app;
use common::factory::{self, *};

fn get_client() -> TestRequest {
    TestRequest::get()
}
fn get_uri() -> String {
    format!("/api/reading_notes/titles")
}

#[actix_web::test]
async fn test_order() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let title_0 = "Title_0".to_string();
    let title_1 = "Title_1".to_string();
    let _reading_note_0 = factory::reading_note(user.id)
        .title(title_0.clone())
        .insert(&db.db)
        .await?;
    let _reading_note_1 = factory::reading_note(user.id)
        .title(title_1.clone())
        .insert(&db.db)
        .await?;
    let _another_reading_note_1 = factory::reading_note(user.id)
        .title(title_1.clone())
        .insert(&db.db)
        .await?;

    let req = get_client().uri(&get_uri()).to_request();
    req.extensions_mut().insert(user.clone());

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), http::StatusCode::OK);

    let body: Vec<String> = test::read_body_json(resp).await;
    let expected = vec![title_1, title_0];

    assert_eq!(body.len(), expected.len());
    for i in 0..body.len() {
        dbg!(i);
        assert_eq!(body[i], expected[i]);
    }

    Ok(())
}

#[actix_web::test]
async fn unauthorized_if_not_logged_in() -> Result<(), DbErr> {
    let Connections { app, .. } = init_app().await?;

    let req = get_client().uri(&get_uri()).to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}
