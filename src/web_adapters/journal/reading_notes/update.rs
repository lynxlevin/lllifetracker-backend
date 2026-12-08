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
use use_cases::journal::reading_notes::{
    types::ReadingNoteUpdateRequest,
    update::{update_reading_note, UpdateReadingNoteError},
};

#[derive(serde::Deserialize, Debug, serde::Serialize)]
struct PathParam {
    reading_note_id: uuid::Uuid,
}

#[put("/{reading_note_id}")]
pub async fn update_reading_note_endpoint(
    db: Data<Db>,
    user: Option<ReqData<user_entity::Model>>,
    req: Json<ReadingNoteUpdateRequest>,
    path_param: Path<PathParam>,
) -> HttpResponse {
    match user {
        Some(user) => {
            match update_reading_note(user.into_inner(), req.into_inner(), path_param.reading_note_id, &db).await {
                Ok(res) => HttpResponse::Ok().json(res),
                Err(e) => match &e {
                    UpdateReadingNoteError::ValidationError(message) => response_400(message),
                    UpdateReadingNoteError::NotFound(message) => response_404(message),
                    UpdateReadingNoteError::InternalServerError(_) => response_500(e),
                },
            }
        }
        None => response_401(),
    }
}
