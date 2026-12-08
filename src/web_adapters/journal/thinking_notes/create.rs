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
use use_cases::journal::thinking_notes::{
    create::{create_thinking_note, CreateThinkingNoteError},
    types::ThinkingNoteCreateRequest,
};

#[post("")]
pub async fn create_thinking_note_endpoint(
    db: Data<Db>,
    user: Option<ReqData<user_entity::Model>>,
    req: Json<ThinkingNoteCreateRequest>,
) -> HttpResponse {
    match user {
        Some(user) => match create_thinking_note(user.into_inner(), req.into_inner(), &db).await {
            Ok(res) => HttpResponse::Created().json(res),
            Err(e) => match &e {
                CreateThinkingNoteError::ValidationError(message) => response_400(message),
                CreateThinkingNoteError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
