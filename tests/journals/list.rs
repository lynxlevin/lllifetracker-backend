use actix_web::{http, test, HttpMessage};
use chrono::{Duration, Utc};
use sea_orm::{ActiveModelTrait, DbErr};

use crate::utils::{init_app, Connections};
use common::factory::{self, *};
use use_cases::journal::types::JournalVisibleWithTags;

#[actix_web::test]
async fn test_order() -> Result<(), DbErr> {
    let Connections { app, db, .. } = init_app().await?;
    let user = factory::user().insert(&db.db).await?;
    let now = Utc::now();
    // NOTE: Active thinking_note comes first
    let thinking_note = factory::thinking_note(user.id)
        .updated_at((now - Duration::days(4)).into())
        .insert(&db.db)
        .await?;
    let diary = factory::diary(user.id).text(None).insert(&db.db).await?;
    // NOTE: resolved_thinking_note order is desc by resolved_at
    let resolved_thinking_note_0 = factory::thinking_note(user.id)
        .updated_at((now - Duration::days(1)).into())
        .resolved_at(Some((now - Duration::days(1)).into()))
        .insert(&db.db)
        .await?;
    let reading_note = factory::reading_note(user.id)
        .date((now - Duration::days(2)).date_naive())
        .title("reading_note_0".to_string())
        .insert(&db.db)
        .await?;
    let resolved_thinking_note_1 = factory::thinking_note(user.id)
        .updated_at((now - Duration::days(3)).into())
        .resolved_at(Some((now - Duration::days(3)).into()))
        .insert(&db.db)
        .await?;

    let req = test::TestRequest::get().uri("/api/journals").to_request();
    req.extensions_mut().insert(user.clone());

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), http::StatusCode::OK);

    let body: Vec<JournalVisibleWithTags> = test::read_body_json(resp).await;
    let expected = vec![
        JournalVisibleWithTags::from((thinking_note, vec![])),
        JournalVisibleWithTags::from((diary, vec![])),
        JournalVisibleWithTags::from((resolved_thinking_note_0, vec![])),
        JournalVisibleWithTags::from((reading_note, vec![])),
        JournalVisibleWithTags::from((resolved_thinking_note_1, vec![])),
    ];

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

    let req = test::TestRequest::get().uri("/api/journals").to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}
