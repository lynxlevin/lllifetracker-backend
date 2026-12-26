use actix_web::{http, test, HttpMessage};
use sea_orm::{ActiveModelTrait, DbErr, EntityTrait};
use use_cases::my_way::actions::types::{ActionUpdateRequest, ActionVisible};

use crate::{actions::helpers::IntoActionResponse, utils::Connections};

use super::super::utils::init_app;
use common::factory;
use entities::action;

#[actix_web::test]
async fn happy_path() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let action = factory::action(user.id).insert(&db.db).await?;

    let new_name = "action_after_update".to_string();
    let new_discipline = "Action after update.".to_string();
    let new_memo = "Some new insights.".to_string();
    let new_color = "#ffffff".to_string();

    let req = test::TestRequest::put()
        .uri(&format!("/api/actions/{}", action.id))
        .set_json(ActionUpdateRequest {
            name: new_name.clone(),
            discipline: Some(new_discipline.clone()),
            memo: Some(new_memo.clone()),
            color: new_color.clone(),
        })
        .to_request();
    req.extensions_mut().insert(user.clone());

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::OK);

    let action_in_db = action::Entity::find_by_id(action.id).one(&db.db).await?.unwrap();
    assert_eq!(action_in_db.user_id, user.id);
    assert_eq!(action_in_db.name, new_name);
    assert_eq!(action_in_db.created_at, action.created_at);
    assert!(action_in_db.updated_at > action.updated_at);
    assert_eq!(action_in_db.discipline, Some(new_discipline));
    assert_eq!(action_in_db.archived, action.archived);
    assert_eq!(action_in_db.ordering, action.ordering);
    assert_eq!(action_in_db.color, new_color);
    assert_eq!(action_in_db.track_type, action.track_type);
    assert_eq!(action_in_db.memo, Some(new_memo));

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
        .uri(&format!("/api/actions/{}", action.id))
        .set_json(ActionUpdateRequest {
            name: "action_after_update_route".to_string(),
            discipline: None,
            memo: None,
            color: action.color,
        })
        .to_request();

    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}

mod validation_errors {
    use super::*;

    #[actix_web::test]
    async fn long_name() -> Result<(), DbErr> {
        let Connections { app, db, .. } = init_app().await?;
        let user = factory::user().insert(&db.db).await?;
        let action = factory::action(user.id).insert(&db.db).await?;

        let long_name = "#1234567".to_string();
        let req = test::TestRequest::put()
            .uri(&format!("/api/actions/{}", action.id))
            .set_json(ActionUpdateRequest {
                name: "action_after_update_route".to_string(),
                discipline: None,
                memo: None,
                color: long_name,
            })
            .to_request();
        req.extensions_mut().insert(user.clone());

        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), http::StatusCode::BAD_REQUEST);

        Ok(())
    }

    #[actix_web::test]
    async fn short_name() -> Result<(), DbErr> {
        let Connections { app, db, .. } = init_app().await?;
        let user = factory::user().insert(&db.db).await?;
        let action = factory::action(user.id).insert(&db.db).await?;

        let short_name = "#12345".to_string();
        let req = test::TestRequest::put()
            .uri(&format!("/api/actions/{}", action.id))
            .set_json(ActionUpdateRequest {
                name: "action_after_update_route".to_string(),
                discipline: None,
                memo: None,
                color: short_name,
            })
            .to_request();
        req.extensions_mut().insert(user.clone());

        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), http::StatusCode::BAD_REQUEST);

        Ok(())
    }

    #[actix_web::test]
    async fn bad_format() -> Result<(), DbErr> {
        let Connections { app, db, .. } = init_app().await?;
        let user = factory::user().insert(&db.db).await?;
        let action = factory::action(user.id).insert(&db.db).await?;

        let bad_format = "$ffffff".to_string();
        let req = test::TestRequest::put()
            .uri(&format!("/api/actions/{}", action.id))
            .set_json(ActionUpdateRequest {
                name: "action_after_update_route".to_string(),
                discipline: None,
                memo: None,
                color: bad_format,
            })
            .to_request();
        req.extensions_mut().insert(user.clone());

        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), http::StatusCode::BAD_REQUEST);

        Ok(())
    }

    #[actix_web::test]
    async fn bad_character() -> Result<(), DbErr> {
        let Connections { app, db, .. } = init_app().await?;
        let user = factory::user().insert(&db.db).await?;
        let action = factory::action(user.id).insert(&db.db).await?;

        let bad_character = "#gggggg".to_string();
        let req = test::TestRequest::put()
            .uri(&format!("/api/actions/{}", action.id))
            .set_json(ActionUpdateRequest {
                name: "action_after_update_route".to_string(),
                discipline: None,
                memo: None,
                color: bad_character,
            })
            .to_request();
        req.extensions_mut().insert(user.clone());

        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), http::StatusCode::BAD_REQUEST);

        Ok(())
    }
}
