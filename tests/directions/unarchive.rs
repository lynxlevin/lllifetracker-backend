use actix_web::{http, test, HttpMessage};
use sea_orm::{ActiveModelTrait, DbErr, EntityTrait};
use use_cases::my_way::directions::types::DirectionVisible;

use crate::{directions::helpers::IntoDirectionResponse, utils::Connections};

use super::super::utils::init_app;
use common::factory::{self, *};
use entities::direction;

#[actix_web::test]
async fn happy_path() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let direction = factory::direction(user.id).archived(true).insert(&db.db).await?;

    let req = test::TestRequest::put()
        .uri(&format!("/api/directions/{}/unarchive", direction.id))
        .to_request();
    req.extensions_mut().insert(user.clone());

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::OK);

    let direction_in_db = direction::Entity::find_by_id(direction.id).one(&db.db).await?.unwrap();
    assert_eq!(direction_in_db.id, direction.id);
    assert_eq!(direction_in_db.user_id, user.id);
    assert_eq!(direction_in_db.name, direction.name);
    assert_eq!(direction_in_db.created_at, direction.created_at);
    assert!(direction_in_db.updated_at > direction.updated_at);
    assert_eq!(direction_in_db.description, direction.description);
    assert_eq!(direction_in_db.archived, false);
    assert_eq!(direction_in_db.ordering, direction.ordering);
    assert_eq!(direction_in_db.category_id, direction.category_id);

    let res: DirectionVisible = test::read_body_json(res).await;
    assert_eq!(direction_in_db.into_direction_visible(), res);

    Ok(())
}

#[actix_web::test]
async fn unauthorized_if_not_logged_in() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let direction = factory::direction(user.id).insert(&db.db).await?;

    let req = test::TestRequest::put()
        .uri(&format!("/api/directions/{}/unarchive", direction.id))
        .to_request();

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}
