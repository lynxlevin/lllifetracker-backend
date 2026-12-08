use actix_web::{
    delete,
    web::{Data, Path, ReqData},
    HttpResponse,
};
use common::{
    db::Db,
    errors::error_responses::{response_401, response_500},
};
use entities::user as user_entity;
use use_cases::journal::thinking_notes::delete::{delete_thinking_note, DeleteThinkingNoteError};

#[derive(serde::Deserialize, Debug, serde::Serialize)]
struct PathParam {
    thinking_note_id: uuid::Uuid,
}

#[delete("/{thinking_note_id}")]
pub async fn delete_thinking_note_endpoint(
    db: Data<Db>,
    user: Option<ReqData<user_entity::Model>>,
    path_param: Path<PathParam>,
) -> HttpResponse {
    match user {
        Some(user) => match delete_thinking_note(user.into_inner(), path_param.thinking_note_id, &db).await {
            Ok(_) => HttpResponse::NoContent().finish(),
            Err(e) => match e {
                DeleteThinkingNoteError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
