use actix_web::{
    get,
    web::{Data, Query, ReqData},
    HttpResponse,
};
use common::{
    db::Db,
    errors::error_responses::{response_400, response_401, response_500},
};
use entities::user as user_entity;
use use_cases::journal::{
    list::{list_journals, ListJournalError},
    types::JournalListQuery,
};

#[get("")]
pub async fn list_journals_endpoint(
    db: Data<Db>,
    user: Option<ReqData<user_entity::Model>>,
    query: Query<JournalListQuery>,
) -> HttpResponse {
    match user {
        Some(user) => match list_journals(user.into_inner(), query.into_inner(), &db).await {
            Ok(res) => HttpResponse::Ok().json(res),
            Err(e) => match e {
                ListJournalError::ValidationError(message) => response_400(&message),
                ListJournalError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
