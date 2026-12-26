use crate::{my_way::ambitions::types::AmbitionVisible, UseCaseError};
use db_adapters::{
    ambition_adapter::{AmbitionAdapter, AmbitionFilter, AmbitionOrder, AmbitionQuery},
    Order::Asc,
};
use db_adapters::user_adapter::Model as UserModel;

#[tracing::instrument(
    fields(
        user.id = user.id.to_string(),
    ),
    skip_all
)]
pub async fn list_ambitions<'a>(
    user: UserModel,
    ambition_adapter: AmbitionAdapter<'a>,
) -> Result<Vec<AmbitionVisible>, UseCaseError> {
    match ambition_adapter
        .filter_eq_user(&user)
        .order_by_ordering_nulls_last(Asc)
        .order_by_created_at(Asc)
        .get_all()
        .await
    {
        Ok(ambitions) => Ok(ambitions
            .into_iter()
            .map(|ambition| AmbitionVisible {
                id: ambition.id,
                name: ambition.name,
                description: ambition.description,
                archived: ambition.archived,
                created_at: ambition.created_at,
                updated_at: ambition.updated_at,
            })
            .collect::<Vec<_>>()),
        Err(e) => Err(UseCaseError::InternalServerError(format!("{:?}", e))),
    }
}
