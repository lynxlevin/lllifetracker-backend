use actix_web::{
    http,
    test::{self, TestRequest},
    HttpMessage,
};
use sea_orm::{ActiveModelTrait, DbErr, EntityTrait};
use use_cases::my_way::directions::{
    types::DirectionVisible, update_display_type::DirectionUpdateDisplayTypeRequest,
};
use uuid::Uuid;

use crate::{directions::helpers::IntoDirectionResponse, utils::Connections};

use super::super::utils::init_app;
use common::factory::{self, DirectionFactory};
use entities::direction::{self, DisplayType};

fn get_client() -> TestRequest {
    TestRequest::put()
}
fn get_uri(direction_id: Uuid) -> String {
    format!("/api/directions/{direction_id}/display_type")
}

#[actix_web::test]
async fn happy_path() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let direction = factory::direction(user.id)
        .display_type(DisplayType::Full)
        .insert(&db.db)
        .await?;
    let new_type = DisplayType::TitleOnly;

    let req = get_client()
        .uri(&get_uri(direction.id))
        .set_json(DirectionUpdateDisplayTypeRequest { display_type: new_type })
        .to_request();
    req.extensions_mut().insert(user.clone());

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::OK);

    let direction_in_db = direction::Entity::find_by_id(direction.id).one(&db.db).await?.unwrap();
    assert_eq!(direction_in_db.display_type, new_type);
    assert!(direction_in_db.updated_at > direction.updated_at);

    let res: DirectionVisible = test::read_body_json(res).await;
    assert_eq!(direction_in_db.into_direction_visible(), res);

    Ok(())
}

#[actix_web::test]
async fn unauthorized_if_not_logged_in() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let direction = factory::direction(user.id).insert(&db.db).await?;

    let req = get_client()
        .uri(&get_uri(direction.id))
        .set_json(DirectionUpdateDisplayTypeRequest { display_type: DisplayType::Full })
        .to_request();

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}
