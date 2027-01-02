use actix_web::{
    put,
    web::{Data, Json, Path, ReqData},
    HttpResponse,
};
use common::{
    db::Db,
    errors::error_responses::{response_401, response_404, response_500},
};
use entities::user as user_entity;
use use_cases::my_way::directions::update_display_type::{
    update_direction_display_type, DirectionUpdateDisplayTypeRequest, UpdateDirectionDisplayTypeError,
};

#[derive(serde::Deserialize, Debug, serde::Serialize)]
struct PathParam {
    direction_id: uuid::Uuid,
}

#[put("/{direction_id}/display_type")]
pub async fn update_direction_display_type_endpoint(
    db: Data<Db>,
    user: Option<ReqData<user_entity::Model>>,
    req: Json<DirectionUpdateDisplayTypeRequest>,
    path_param: Path<PathParam>,
) -> HttpResponse {
    match user {
        Some(user) => {
            match update_direction_display_type(user.into_inner(), req.into_inner(), path_param.direction_id, &db)
                .await
            {
                Ok(res) => HttpResponse::Ok().json(res),
                Err(e) => match &e {
                    UpdateDirectionDisplayTypeError::NotFoundError(message) => response_404(message),
                    UpdateDirectionDisplayTypeError::InternalServerError(_) => response_500(e),
                },
            }
        }
        None => response_401(),
    }
}
