use actix_web::{
    delete,
    web::{Data, Path, ReqData},
    HttpResponse,
};
use common::{
    db::Db,
    errors::error_responses::{response_401, response_404, response_500},
};
use domain_services::diary_service::DiaryService;
use entities::user as user_entity;
use use_cases::journal::diaries::delete::{delete_diary, DeleteDiaryError};

#[derive(serde::Deserialize, Debug, serde::Serialize)]
struct PathParam {
    diary_id: uuid::Uuid,
}

#[delete("/{diary_id}")]
pub async fn delete_diary_endpoint(
    db: Data<Db>,
    user: Option<ReqData<user_entity::Model>>,
    path_param: Path<PathParam>,
) -> HttpResponse {
    match user {
        Some(user) => match delete_diary(user.into_inner(), path_param.diary_id, DiaryService::init(&db)).await {
            Ok(_) => HttpResponse::NoContent().finish(),
            Err(e) => match e {
                DeleteDiaryError::NotFound(message) => response_404(message),
                DeleteDiaryError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
