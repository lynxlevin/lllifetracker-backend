use actix_web::{http, test, HttpMessage};
use sea_orm::{ActiveModelTrait, DbErr, EntityTrait};
use use_cases::my_way::actions::types::{ActionTrackTypeConversionRequest, ActionVisible};

use crate::{actions::helpers::IntoActionResponse, utils::Connections};

use super::super::utils::init_app;
use common::factory::{self, *};
use entities::action::{self, ActionTrackType};

#[actix_web::test]
async fn happy_path_time_span_to_count() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let action = factory::action(user.id)
        .track_type(ActionTrackType::TimeSpan)
        .insert(&db.db)
        .await?;

    let req = test::TestRequest::put()
        .uri(&format!("/api/actions/{}/track_type", action.id))
        .set_json(ActionTrackTypeConversionRequest { track_type: ActionTrackType::Count })
        .to_request();
    req.extensions_mut().insert(user.clone());

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::OK);

    let action_in_db = action::Entity::find_by_id(action.id).one(&db.db).await?.unwrap();
    assert_eq!(action_in_db.user_id, user.id);
    assert_eq!(action_in_db.name, action.name);
    assert_eq!(action_in_db.created_at, action.created_at);
    assert!(action_in_db.updated_at > action.updated_at);
    assert_eq!(action_in_db.discipline, action.discipline);
    assert_eq!(action_in_db.archived, action.archived);
    assert_eq!(action_in_db.ordering, action.ordering);
    assert_eq!(action_in_db.color, action.color);
    assert_eq!(action_in_db.track_type, ActionTrackType::Count);
    assert_eq!(action_in_db.memo, action.memo);

    let res: ActionVisible = test::read_body_json(res).await;
    assert_eq!(action_in_db.into_action_visible(), res);

    Ok(())
}

#[actix_web::test]
async fn happy_path_count_to_time_span() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let action = factory::action(user.id)
        .track_type(ActionTrackType::Count)
        .insert(&db.db)
        .await?;

    let req = test::TestRequest::put()
        .uri(&format!("/api/actions/{}/track_type", action.id))
        .set_json(ActionTrackTypeConversionRequest { track_type: ActionTrackType::TimeSpan })
        .to_request();
    req.extensions_mut().insert(user.clone());

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::OK);

    let action_in_db = action::Entity::find_by_id(action.id).one(&db.db).await?.unwrap();
    assert_eq!(action_in_db.user_id, user.id);
    assert_eq!(action_in_db.name, action.name);
    assert_eq!(action_in_db.created_at, action.created_at);
    assert!(action_in_db.updated_at > action.updated_at);
    assert_eq!(action_in_db.discipline, action.discipline);
    assert_eq!(action_in_db.archived, action.archived);
    assert_eq!(action_in_db.ordering, action.ordering);
    assert_eq!(action_in_db.color, action.color);
    assert_eq!(action_in_db.track_type, ActionTrackType::TimeSpan);
    assert_eq!(action_in_db.memo, action.memo);

    let res: ActionVisible = test::read_body_json(res).await;
    assert_eq!(action_in_db.into_action_visible(), res);

    Ok(())
}

#[actix_web::test]
async fn happy_path_no_change() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let action = factory::action(user.id)
        .track_type(ActionTrackType::TimeSpan)
        .insert(&db.db)
        .await?;

    let req = test::TestRequest::put()
        .uri(&format!("/api/actions/{}/track_type", action.id))
        .set_json(ActionTrackTypeConversionRequest { track_type: ActionTrackType::TimeSpan })
        .to_request();
    req.extensions_mut().insert(user.clone());

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::OK);

    let action_in_db = action::Entity::find_by_id(action.id).one(&db.db).await?.unwrap();
    assert_eq!(action_in_db.user_id, user.id);
    assert_eq!(action_in_db.name, action.name);
    assert_eq!(action_in_db.created_at, action.created_at);
    assert_eq!(action_in_db.updated_at, action.updated_at);
    assert_eq!(action_in_db.discipline, action.discipline);
    assert_eq!(action_in_db.archived, action.archived);
    assert_eq!(action_in_db.ordering, action.ordering);
    assert_eq!(action_in_db.color, action.color);
    assert_eq!(action_in_db.track_type, ActionTrackType::TimeSpan);
    assert_eq!(action_in_db.memo, action.memo);

    let res: ActionVisible = test::read_body_json(res).await;
    assert_eq!(action_in_db.into_action_visible(), res);

    Ok(())
}

#[actix_web::test]
async fn unauthorized_if_not_logged_in() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let action = factory::action(user.id).insert(&db.db).await?;

    let req = test::TestRequest::put()
        .uri(&format!("/api/actions/{}/track_type", action.id))
        .set_json(ActionTrackTypeConversionRequest { track_type: ActionTrackType::Count })
        .to_request();

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}
