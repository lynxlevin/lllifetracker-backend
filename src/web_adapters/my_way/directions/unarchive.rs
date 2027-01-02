use actix_web::{
    put,
    web::{Data, Path, ReqData},
    HttpResponse,
};
use common::{
    db::Db,
    errors::error_responses::{response_401, response_404, response_500},
};
use entities::user as user_entity;
use use_cases::my_way::directions::unarchive::{unarchive_direction, UnarchiveDirectionError};

#[derive(serde::Deserialize, Debug, serde::Serialize)]
struct PathParam {
    direction_id: uuid::Uuid,
}

#[put("/{direction_id}/unarchive")]
pub async fn unarchive_direction_endpoint(
    db: Data<Db>,
    user: Option<ReqData<user_entity::Model>>,
    path_param: Path<PathParam>,
) -> HttpResponse {
    match user {
        Some(user) => match unarchive_direction(user.into_inner(), path_param.direction_id, &db).await {
            Ok(res) => HttpResponse::Ok().json(res),
            Err(e) => match &e {
                UnarchiveDirectionError::NotFoundError(message) => response_404(message),
                UnarchiveDirectionError::InternalServerError(_) => response_500(e),
            },
        },
        None => response_401(),
    }
}
