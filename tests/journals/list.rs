use actix_web::{
    http,
    test::{self, TestRequest},
    HttpMessage,
};
use chrono::{Duration, Utc};
use sea_orm::{ActiveModelTrait, DbErr};

use crate::{
    journals::helpers::IntoJournalResponse,
    utils::{init_app, Connections},
};
use common::factory::{self, *};
use use_cases::journal::types::JournalVisible;

fn get_client() -> TestRequest {
    TestRequest::get()
}
fn get_uri(date_gte: Option<String>, date_lte: Option<String>) -> String {
    let has_no_query = date_gte.is_none() && date_lte.is_none();
    if has_no_query {
        format!("/api/journals")
    } else {
        let mut queries = vec![];
        if let Some(date_gte) = date_gte {
            queries.push(format!("date_gte={date_gte}"));
        }
        if let Some(date_lte) = date_lte {
            queries.push(format!("date_lte={date_lte}"));
        }
        format!("/api/journals?{}", queries.join("&"))
    }
}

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

    let req = get_client().uri(&get_uri(None, None)).to_request();
    req.extensions_mut().insert(user.clone());

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), http::StatusCode::OK);

    let body: Vec<JournalVisible> = test::read_body_json(resp).await;
    let expected = vec![
        thinking_note.into_journal(vec![]),
        diary.into_journal(vec![]),
        resolved_thinking_note_0.into_journal(vec![]),
        reading_note.into_journal(vec![]),
        resolved_thinking_note_1.into_journal(vec![]),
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

    let req = get_client().uri(&get_uri(None, None)).to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), http::StatusCode::UNAUTHORIZED);

    Ok(())
}

mod date_query {
    use chrono::DateTime;
    use entities::user::TimezoneEnum;

    use super::*;

    #[actix_web::test]
    async fn test_date_lgte() -> Result<(), DbErr> {
        let Connections { app, db, .. } = init_app().await?;
        let user = factory::user().insert(&db.db).await?;
        let now = user.timezone.convert_utc(Utc::now());
        let one_day_ago = now - Duration::days(1);
        let one_day_later = now + Duration::days(1);
        let _diary_0 = factory::diary(user.id)
            .date(one_day_ago.date_naive())
            .insert(&db.db)
            .await?;
        let diary_1 = factory::diary(user.id).date(now.date_naive()).insert(&db.db).await?;
        let _diary_2 = factory::diary(user.id)
            .date(one_day_later.date_naive())
            .insert(&db.db)
            .await?;
        let _reading_note_0 = factory::reading_note(user.id)
            .date(one_day_ago.date_naive())
            .insert(&db.db)
            .await?;
        let reading_note_1 = factory::reading_note(user.id)
            .date(now.date_naive())
            .insert(&db.db)
            .await?;
        let _reading_note_2 = factory::reading_note(user.id)
            .date(one_day_later.date_naive())
            .insert(&db.db)
            .await?;
        let _thinking_note_0 = factory::thinking_note(user.id)
            .resolved_at(Some(one_day_ago.into()))
            .insert(&db.db)
            .await?;
        let thinking_note_1 = factory::thinking_note(user.id)
            .resolved_at(Some(now.into()))
            .insert(&db.db)
            .await?;
        let _thinking_note_2 = factory::thinking_note(user.id)
            .resolved_at(Some(one_day_later.into()))
            .insert(&db.db)
            .await?;

        let req = get_client()
            .uri(&get_uri(
                Some(now.date_naive().to_string()),
                Some(now.date_naive().to_string()),
            ))
            .to_request();
        req.extensions_mut().insert(user.clone());

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), http::StatusCode::OK);

        let body: Vec<JournalVisible> = test::read_body_json(resp).await;
        let expected = vec![
            diary_1.into_journal(vec![]),
            reading_note_1.into_journal(vec![]),
            thinking_note_1.into_journal(vec![]),
        ];

        assert_eq!(body.len(), expected.len());
        for i in 0..body.len() {
            dbg!(i);
            assert_eq!(body[i], expected[i]);
        }

        Ok(())
    }

    #[actix_web::test]
    async fn test_user_timezone_comprehension_asia_tokyo() -> Result<(), DbErr> {
        let Connections { app, db, .. } = init_app().await?;
        let user = factory::user().timezone(TimezoneEnum::AsiaTokyo).insert(&db.db).await?;
        let two_days_ago = DateTime::parse_from_rfc3339("2026-12-28T23:59:59+09:00").unwrap();
        let one_day_ago = DateTime::parse_from_rfc3339("2026-12-29T00:00:00+09:00").unwrap();
        let today = DateTime::parse_from_rfc3339("2026-12-30T00:00:00+09:00").unwrap();
        let _thinking_note_0 = factory::thinking_note(user.id)
            .resolved_at(Some(two_days_ago.into()))
            .insert(&db.db)
            .await?;
        let thinking_note_1 = factory::thinking_note(user.id)
            .resolved_at(Some(one_day_ago.into()))
            .insert(&db.db)
            .await?;
        let _thinking_note_2 = factory::thinking_note(user.id)
            .resolved_at(Some(today.into()))
            .insert(&db.db)
            .await?;

        let req = get_client()
            .uri(&get_uri(Some("2026-12-29".to_string()), Some("2026-12-29".to_string())))
            .to_request();
        req.extensions_mut().insert(user.clone());

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), http::StatusCode::OK);

        let body: Vec<JournalVisible> = test::read_body_json(resp).await;
        let expected = vec![thinking_note_1.into_journal(vec![])];

        assert_eq!(body.len(), expected.len());
        for i in 0..body.len() {
            dbg!(i);
            assert_eq!(body[i], expected[i]);
        }

        Ok(())
    }

    #[actix_web::test]
    async fn test_unresolved_thinking_note_is_returned_only_when_today_is_in_scope() -> Result<(), DbErr> {
        let Connections { app, db, .. } = init_app().await?;
        let user = factory::user().timezone(TimezoneEnum::AsiaTokyo).insert(&db.db).await?;
        let today = user.timezone.convert_utc(Utc::now()).date_naive();
        let one_day_ago = today - Duration::days(1);
        let unresolved_thinking_note = factory::thinking_note(user.id).insert(&db.db).await?;

        for (case, date_lte, expected) in [
            ("one_day_ago", Some(one_day_ago.to_string()), vec![]),
            (
                "today",
                Some(today.to_string()),
                vec![unresolved_thinking_note.clone().into_journal(vec![])],
            ),
            ("no_query", None, vec![unresolved_thinking_note.into_journal(vec![])]),
        ] {
            dbg!(case);
            let req = get_client().uri(&get_uri(None, date_lte)).to_request();
            req.extensions_mut().insert(user.clone());

            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), http::StatusCode::OK);

            let body: Vec<JournalVisible> = test::read_body_json(resp).await;
            assert_eq!(body, expected);
        }

        Ok(())
    }
}
