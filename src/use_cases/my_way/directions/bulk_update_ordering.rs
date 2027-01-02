use db_adapters::user_adapter::Model as UserModel;
use domain_services::direction_service::{
    DirectionBulkUpdateOrderingParams, DirectionService, DirectionServiceError, DirectionServiceMutation,
};
use domain_services::Db;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Fuzzy Ordering Design Decision
/// Ordering doesn’t need to be correctly serialized in the backend
/// - Skipping some numbers is OK.
///     => So no need for any handling when deleting or archiving an direction.
/// - Ordering numbers can be larger than the number of directions.
/// - Ordering number can be null, and null directions will be sorted last.
/// - Duplicate ordering numbers are OK, although there’s no knowing how those directions will be sorted, it only happens when un-archiving an direction.
///     => So it does not perplex the user.
///
/// Frontend takes care of that, because it’s simpler that way.
/// No need for handling ordering when creating, updating, archiving, un-archiving and deleting an direction.
/// Ordering numbers need only be updated on this endpoint.

#[derive(Debug, Error)]
pub enum BulkUpdateDirectionOrderingError {
    #[error("{0}")]
    InternalServerError(String),
}
impl From<DirectionServiceError> for BulkUpdateDirectionOrderingError {
    fn from(e: DirectionServiceError) -> Self {
        match e {
            _ => Self::InternalServerError(e.to_string()),
        }
    }
}

#[derive(Deserialize, Debug, Serialize)]
pub struct DirectionBulkUpdateOrderingRequest {
    pub ordering: Vec<uuid::Uuid>,
}
impl DirectionBulkUpdateOrderingRequest {
    fn to_string(&self) -> String {
        let Self { ordering } = self;
        let ordering_length = ordering.len();
        format!("ordering.len={ordering_length}")
    }
}

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
        params = params.to_string(),
    ),
    skip_all
)]
pub async fn bulk_update_direction_ordering<'a>(
    user: UserModel,
    params: DirectionBulkUpdateOrderingRequest,
    db: &Db,
) -> Result<(), BulkUpdateDirectionOrderingError> {
    let DirectionBulkUpdateOrderingRequest { ordering } = params;
    let direction_service = DirectionService::init(db);
    direction_service
        .bulk_update_ordering(DirectionBulkUpdateOrderingParams {
            user_id: user.id,
            direction_ids_in_order: ordering,
        })
        .await?;

    Ok(())
}
