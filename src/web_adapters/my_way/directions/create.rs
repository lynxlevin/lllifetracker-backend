use actix_web::{
    post,
    web::{Data, Json, ReqData},
    HttpResponse,
};
use common::{
    db::Db,
    errors::error_responses::{response_401, response_500},
};
use entities::user as user_entity;
use use_cases::my_way::directions::create::{create_direction, CreateDirectionError, DirectionCreateRequest};

#[post("")]
pub async fn create_direction_endpoint(
    db: Data<Db>,
    user: Option<ReqData<user_entity::Model>>,
    req: Json<DirectionCreateRequest>,
) -> HttpResponse {
    match user {
        Some(user) => match create_direction(user.into_inner(), req.into_inner(), &db).await {
            Ok(res) => HttpResponse::Created().json(res),
            Err(e) => match e {
                CreateDirectionError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
