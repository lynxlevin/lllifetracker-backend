use actix_web::{
    post,
    web::{Data, Json, ReqData},
    HttpResponse,
};
use common::db::Db;
use entities::user as user_entity;
use use_cases::journal::{
    search::{search_journals, SearchJournalError},
    types::JournalSearchRequest,
};

use common::errors::error_responses::{response_401, response_500};

#[post("search")]
pub async fn search_journals_endpoint(
    db: Data<Db>,
    user: Option<ReqData<user_entity::Model>>,
    params: Json<JournalSearchRequest>,
) -> HttpResponse {
    match user {
        Some(user) => match search_journals(user.into_inner(), params.into_inner(), &db).await {
            Ok(res) => HttpResponse::Ok().json(res),
            Err(e) => match e {
                SearchJournalError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
