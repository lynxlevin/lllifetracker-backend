use actix_web::{http, test, HttpMessage};
use sea_orm::{ActiveModelTrait, DbErr};
use use_cases::my_way::direction_categories::types::DirectionCategoryVisible;

use crate::{direction_categories::helpers::IntoDirectionCategoryResponse, utils::Connections};

use super::super::utils::init_app;
use common::factory::{self, *};

#[actix_web::test]
async fn happy_path() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let category_0 = factory::direction_category(user.id)
        .ordering(Some(2))
        .insert(&db.db)
        .await?;
    let category_1 = factory::direction_category(user.id)
        .ordering(Some(1))
        .insert(&db.db)
        .await?;
    let category_2 = factory::direction_category(user.id)
        .ordering(None)
        .insert(&db.db)
        .await?;

    let req = test::TestRequest::get().uri("/api/direction_categories").to_request();
    req.extensions_mut().insert(user.clone());

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), http::StatusCode::OK);

    let res: Vec<DirectionCategoryVisible> = test::read_body_json(resp).await;
    let expected = vec![
        category_1.into_direction_category_visible(),
        category_0.into_direction_category_visible(),
        category_2.into_direction_category_visible(),
    ];

    assert_eq!(res, expected);

    Ok(())
}

#[actix_web::test]
async fn unauthorized_if_not_logged_in() -> Result<(), DbErr> {
    let Connections { app, .. } = init_app().await?;

    let req = test::TestRequest::get().uri("/api/direction_categories").to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}
