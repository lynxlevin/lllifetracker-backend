use actix_web::{http, test, HttpMessage};
use entities::action::ActionTrackType;
use sea_orm::{ActiveModelTrait, DbErr};
use use_cases::my_way::actions::types::ActionVisible;

use crate::{actions::helpers::IntoActionResponse, utils::Connections};

use super::super::utils::init_app;
use common::factory::{self, *};

#[actix_web::test]
async fn happy_path() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let mut actions = create_actions(
        vec![
            ActionParam { name: "action_0", track_type: None, archived: false, ..Default::default() },
            ActionParam {
                name: "action_1",
                track_type: Some(ActionTrackType::Count),
                archived: false,
                ..Default::default()
            },
            ActionParam { name: "archived_action", track_type: None, archived: true, ..Default::default() },
        ],
        &user,
        &db,
    )
    .await?;
    let action_0 = actions.remove("action_0").unwrap();
    let action_1 = actions.remove("action_1").unwrap();
    let archived_action = actions.remove("archived_action").unwrap();

    let req = test::TestRequest::get().uri("/api/actions").to_request();
    req.extensions_mut().insert(user.clone());

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), http::StatusCode::OK);

    let res: Vec<ActionVisible> = test::read_body_json(resp).await;

    let expected = vec![
        action_0.into_action_visible(),
        action_1.into_action_visible(),
        archived_action.into_action_visible(),
    ];

    assert_eq!(res.len(), expected.len());
    assert_eq!(res[0], expected[0]);
    assert_eq!(res[1], expected[1]);

    Ok(())
}

#[actix_web::test]
async fn unauthorized_if_not_logged_in() -> Result<(), DbErr> {
    let Connections { app, .. } = init_app().await?;

    let req = test::TestRequest::get().uri("/api/actions").to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}
