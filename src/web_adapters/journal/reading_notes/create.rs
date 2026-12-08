use actix_web::{
    post,
    web::{Data, Json, ReqData},
    HttpResponse,
};
use common::{
    db::Db,
    errors::error_responses::{response_400, response_401, response_500},
};
use entities::user as user_entity;
use use_cases::journal::reading_notes::{
    create::{create_reading_note, CreateReadingNoteError},
    types::ReadingNoteCreateRequest,
};

#[post("")]
pub async fn create_reading_note_endpoint(
    db: Data<Db>,
    user: Option<ReqData<user_entity::Model>>,
    req: Json<ReadingNoteCreateRequest>,
) -> HttpResponse {
    match user {
        Some(user) => match create_reading_note(user.into_inner(), req.into_inner(), &db).await {
            Ok(res) => HttpResponse::Created().json(res),
            Err(e) => match &e {
                CreateReadingNoteError::ValidationError(message) => response_400(message),
                CreateReadingNoteError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
