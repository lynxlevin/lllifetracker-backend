use actix_web::{
    post,
    web::{Data, Json, ReqData},
    HttpResponse,
};
use common::{
    db::Db,
    errors::error_responses::{response_400, response_401, response_500},
};
use domain_services::diary_service::DiaryService;
use entities::user as user_entity;
use use_cases::journal::diaries::{
    create::{create_diary, CreateDiaryError},
    types::DiaryCreateRequest,
};

#[post("")]
pub async fn create_diary_endpoint(
    db: Data<Db>,
    user: Option<ReqData<user_entity::Model>>,
    req: Json<DiaryCreateRequest>,
) -> HttpResponse {
    match user {
        Some(user) => match create_diary(user.into_inner(), req.into_inner(), DiaryService::init(&db)).await {
            Ok(res) => HttpResponse::Created().json(res),
            Err(e) => match &e {
                CreateDiaryError::ValidationError(message) => response_400(message),
                CreateDiaryError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
