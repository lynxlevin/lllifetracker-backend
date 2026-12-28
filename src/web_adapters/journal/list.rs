use actix_web::{
    get,
    web::{Data, ReqData},
    HttpResponse,
};
use common::{
    db::Db,
    errors::error_responses::{response_401, response_500},
};
use entities::user as user_entity;
use use_cases::journal::list::{list_journals, ListJournalError};

#[get("")]
pub async fn list_journals_endpoint(db: Data<Db>, user: Option<ReqData<user_entity::Model>>) -> HttpResponse {
    match user {
        Some(user) => match list_journals(user.into_inner(), &db).await {
            Ok(res) => HttpResponse::Ok().json(res),
            Err(e) => match e {
                ListJournalError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
