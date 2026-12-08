use actix_web::{
    put,
    web::{Data, Json, Path, ReqData},
    HttpResponse,
};
use common::{
    db::Db,
    errors::error_responses::{response_400, response_401, response_404, response_500},
};
use entities::user as user_entity;
use use_cases::journal::thinking_notes::{
    types::ThinkingNoteUpdateRequest,
    update::{update_thinking_note, UpdateThinkingNoteError},
};

#[derive(serde::Deserialize, Debug, serde::Serialize)]
struct PathParam {
    thinking_note_id: uuid::Uuid,
}

#[put("/{thinking_note_id}")]
pub async fn update_thinking_note_endpoint(
    db: Data<Db>,
    user: Option<ReqData<user_entity::Model>>,
    req: Json<ThinkingNoteUpdateRequest>,
    path_param: Path<PathParam>,
) -> HttpResponse {
    match user {
        Some(user) => {
            match update_thinking_note(user.into_inner(), req.into_inner(), path_param.thinking_note_id, &db).await
            {
                Ok(res) => HttpResponse::Ok().json(res),
                Err(e) => match &e {
                    UpdateThinkingNoteError::ValidationError(message) => response_400(message),
                    UpdateThinkingNoteError::NotFound(message) => response_404(message),
                    UpdateThinkingNoteError::InternalServerError(_) => response_500(e),
                },
            }
        }
        None => response_401(),
    }
}
