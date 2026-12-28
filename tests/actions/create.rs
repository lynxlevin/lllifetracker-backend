use actix_web::{http, test, HttpMessage};
use sea_orm::{ActiveModelTrait, ColumnTrait, DbErr, EntityTrait, QueryFilter};
use use_cases::my_way::actions::types::{ActionCreateRequest, ActionVisible};

use crate::{actions::helpers::IntoActionResponse, utils::Connections};

use super::super::utils::init_app;
use common::factory;
use entities::{
    action::{self, ActionTrackType},
    tag::{self, TagType},
};

#[actix_web::test]
async fn happy_path() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;

    let name = "create_action".to_string();
    let discipline = "Create action.".to_string();
    let memo = "Something important.".to_string();
    let color = "#385749".to_string();
    let req = test::TestRequest::post()
        .uri("/api/actions")
        .set_json(ActionCreateRequest {
            name: name.clone(),
            discipline: Some(discipline.clone()),
            memo: Some(memo.clone()),
            color: Some(color.clone()),
            track_type: ActionTrackType::Count,
        })
        .to_request();
    req.extensions_mut().insert(user.clone());

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::CREATED);

    let res: ActionVisible = test::read_body_json(res).await;

    let action_in_db = action::Entity::find_by_id(res.id).one(&db.db).await?.unwrap();
    assert_eq!(action_in_db.user_id, user.id);
    assert_eq!(action_in_db.name, name);
    assert_eq!(action_in_db.discipline, Some(discipline));
    assert_eq!(action_in_db.archived, false);
    assert_eq!(action_in_db.ordering, None);
    assert_eq!(action_in_db.color, color);
    assert_eq!(action_in_db.track_type, ActionTrackType::Count);
    assert_eq!(action_in_db.memo, Some(memo));

    assert_eq!(action_in_db.into_action_visible(), res);

    let tag_in_db = tag::Entity::find()
        .filter(tag::Column::UserId.eq(user.id))
        .filter(tag::Column::ActionId.eq(res.id))
        .filter(tag::Column::AmbitionId.is_null())
        .filter(tag::Column::DirectionId.is_null())
        .filter(tag::Column::Type.eq(TagType::Action))
        .one(&db.db)
        .await?;
    assert!(tag_in_db.is_some());

    Ok(())
}

#[actix_web::test]
async fn unauthorized_if_not_logged_in() -> Result<(), DbErr> {
    let Connections { app, .. } = init_app().await?;

    let req = test::TestRequest::post()
        .uri("/api/actions")
        .set_json(ActionCreateRequest {
            name: "Test create_action not logged in".to_string(),
            discipline: None,
            memo: None,
            color: None,
            track_type: ActionTrackType::TimeSpan,
        })
        .to_request();

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}
