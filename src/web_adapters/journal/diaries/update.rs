use actix_web::{
    put,
    web::{Data, Json, Path, ReqData},
    HttpResponse,
};
use common::{
    db::Db,
    errors::error_responses::{response_400, response_401, response_404, response_500},
};
use domain_services::diary_service::DiaryService;
use entities::user as user_entity;
use use_cases::journal::diaries::{
    types::DiaryUpdateRequest,
    update::{update_diary, UpdateDiaryError},
};
use uuid::Uuid;

#[derive(serde::Deserialize, Debug, serde::Serialize)]
struct PathParam {
    diary_id: Uuid,
}

#[put("/{diary_id}")]
pub async fn update_diary_endpoint(
    db: Data<Db>,
    user: Option<ReqData<user_entity::Model>>,
    req: Json<DiaryUpdateRequest>,
    path_param: Path<PathParam>,
) -> HttpResponse {
    match user {
        Some(user) => {
            match update_diary(
                user.into_inner(),
                req.into_inner(),
                path_param.diary_id,
                DiaryService::init(&db),
            )
            .await
            {
                Ok(res) => HttpResponse::Ok().json(res),
                Err(e) => match &e {
                    UpdateDiaryError::NotFound(message) => response_404(message),
                    UpdateDiaryError::ValidationError(message) => response_400(message),
                    UpdateDiaryError::InternalServerError(_) => response_500(e),
                },
            }
        }
        None => response_401(),
    }
}
