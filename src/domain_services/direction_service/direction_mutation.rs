use std::future::Future;

use chrono::Utc;
use entities::{
    direction::{ActiveModel, Column, DisplayType, Entity, Model},
    direction_category,
    tag::{self, TagType},
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, EntityTrait, IntoActiveModel, ModelTrait, QueryFilter,
    SelectExt,
};
use serde::Serialize;
use uuid::Uuid;

use crate::direction_service::{DirectionService, DirectionServiceError};

#[derive(Serialize, Debug, Clone)]
pub struct DirectionCreateParams {
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub user_id: Uuid,
}
#[derive(Serialize, Debug, Clone)]
pub struct DirectionUpdateParams {
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub user_id: Uuid,
    pub direction_id: Uuid,
}
#[derive(Serialize, Debug, Clone)]
pub struct DirectionUpdateDisplayTypeParams {
    pub display_type: DisplayType,
    pub user_id: Uuid,
    pub direction_id: Uuid,
}
#[derive(Serialize, Debug, Clone)]
pub struct DirectionBulkUpdateOrderingParams {
    pub user_id: Uuid,
    pub direction_ids_in_order: Vec<Uuid>,
}
#[derive(Serialize, Debug, Clone)]
pub struct DirectionArchiveParams {
    pub user_id: Uuid,
    pub direction_id: Uuid,
}
#[derive(Serialize, Debug, Clone)]
pub struct DirectionUnarchiveParams {
    pub user_id: Uuid,
    pub direction_id: Uuid,
}
#[derive(Serialize, Debug, Clone)]
pub struct DirectionDeleteParams {
    pub user_id: Uuid,
    pub direction_id: Uuid,
}
pub trait DirectionServiceMutation {
    fn create(&self, params: DirectionCreateParams) -> impl Future<Output = Result<Model, DirectionServiceError>>;
    fn update(&self, params: DirectionUpdateParams) -> impl Future<Output = Result<Model, DirectionServiceError>>;
    fn update_display_type(
        &self,
        params: DirectionUpdateDisplayTypeParams,
    ) -> impl Future<Output = Result<Model, DirectionServiceError>>;
    fn bulk_update_ordering(
        &self,
        params: DirectionBulkUpdateOrderingParams,
    ) -> impl Future<Output = Result<(), DirectionServiceError>>;
    fn archive(
        &self,
        params: DirectionArchiveParams,
    ) -> impl Future<Output = Result<Model, DirectionServiceError>>;
    fn unarchive(
        &self,
        params: DirectionUnarchiveParams,
    ) -> impl Future<Output = Result<Model, DirectionServiceError>>;
    fn delete(&self, params: DirectionDeleteParams) -> impl Future<Output = Result<(), DirectionServiceError>>;
}

impl DirectionServiceMutation for DirectionService<'_> {
    async fn create(&self, params: DirectionCreateParams) -> Result<Model, DirectionServiceError> {
        let DirectionCreateParams { name, description, category_id, user_id } = params;
        let category_id = match category_id {
            Some(category_id) => direction_category::Entity::find()
                .filter(direction_category::Column::UserId.eq(user_id))
                .filter(direction_category::Column::Id.eq(category_id))
                .exists(self.db)
                .await?
                .then_some(category_id),
            None => None,
        };
        let direction = self
            .db
            .transaction_async(async |txn| {
                let direction = ActiveModel {
                    user_id: Set(user_id),
                    name: Set(name),
                    description: Set(description),
                    category_id: Set(category_id),
                    ..Default::default()
                }
                .insert(txn)
                .await?;

                tag::ActiveModel {
                    id: Set(uuid::Uuid::now_v7()),
                    user_id: Set(user_id),
                    direction_id: Set(Some(direction.id)),
                    r#type: Set(TagType::Direction),
                    ..Default::default()
                }
                .insert(txn)
                .await?;

                Ok(direction)
            })
            .await?;

        Ok(direction)
    }

    async fn update(&self, params: DirectionUpdateParams) -> Result<Model, DirectionServiceError> {
        let DirectionUpdateParams { name, description, category_id, user_id, direction_id } = params;
        let category_id = match category_id {
            Some(category_id) => direction_category::Entity::find()
                .filter(direction_category::Column::UserId.eq(user_id))
                .filter(direction_category::Column::Id.eq(category_id))
                .exists(self.db)
                .await?
                .then_some(category_id),
            None => None,
        };

        let direction = Entity::find()
            .filter(Column::UserId.eq(user_id))
            .filter(Column::Id.eq(direction_id))
            .one(self.db)
            .await?
            .ok_or(DirectionServiceError::DirectionNotFound())?;

        let mut direction = direction.into_active_model();
        direction.name = Set(name);
        direction.description = Set(description);
        direction.category_id = Set(category_id);
        direction.updated_at = Set(Utc::now().into());
        let direction = direction.update(self.db).await?;

        Ok(direction)
    }

    async fn update_display_type(
        &self,
        params: DirectionUpdateDisplayTypeParams,
    ) -> Result<Model, DirectionServiceError> {
        let DirectionUpdateDisplayTypeParams { display_type, user_id, direction_id } = params;

        let direction = Entity::find()
            .filter(Column::UserId.eq(user_id))
            .filter(Column::Id.eq(direction_id))
            .one(self.db)
            .await?
            .ok_or(DirectionServiceError::DirectionNotFound())?;

        let mut direction = direction.into_active_model();
        direction.display_type = Set(display_type);
        direction.updated_at = Set(Utc::now().into());
        let direction = direction.update(self.db).await?;

        Ok(direction)
    }

    async fn bulk_update_ordering(
        &self,
        params: DirectionBulkUpdateOrderingParams,
    ) -> Result<(), DirectionServiceError> {
        let DirectionBulkUpdateOrderingParams { user_id, direction_ids_in_order } = params;
        let directions = Entity::find()
            .filter(Column::UserId.eq(user_id))
            .filter(Column::Id.is_in(direction_ids_in_order.clone()))
            .all(self.db)
            .await?;

        self.db
            .transaction_async(async |txn| {
                for direction in directions {
                    let order = direction_ids_in_order.iter().position(|id| id == &direction.id);
                    if let Some(order) = order {
                        let mut direction = direction.into_active_model();
                        direction.ordering = Set(Some((order + 1) as i32));
                        direction.update(txn).await?;
                    }
                }
                Ok(())
            })
            .await?;

        Ok(())
    }

    async fn archive(&self, params: DirectionArchiveParams) -> Result<Model, DirectionServiceError> {
        let DirectionArchiveParams { user_id, direction_id } = params;
        let direction = Entity::find_by_id(direction_id)
            .filter(Column::UserId.eq(user_id))
            .one(self.db)
            .await?
            .ok_or(DirectionServiceError::DirectionNotFound())?;

        let mut direction = direction.into_active_model();
        direction.archived = Set(true);
        direction.updated_at = Set(Utc::now().into());
        let direction = direction.update(self.db).await?;

        Ok(direction)
    }

    async fn unarchive(&self, params: DirectionUnarchiveParams) -> Result<Model, DirectionServiceError> {
        let DirectionUnarchiveParams { user_id, direction_id } = params;
        let direction = Entity::find_by_id(direction_id)
            .filter(Column::UserId.eq(user_id))
            .one(self.db)
            .await?
            .ok_or(DirectionServiceError::DirectionNotFound())?;

        let mut direction = direction.into_active_model();
        direction.archived = Set(false);
        direction.updated_at = Set(Utc::now().into());
        let direction = direction.update(self.db).await?;

        Ok(direction)
    }

    async fn delete(&self, params: DirectionDeleteParams) -> Result<(), DirectionServiceError> {
        let DirectionDeleteParams { user_id, direction_id } = params;
        let direction = Entity::find_by_id(direction_id)
            .filter(Column::UserId.eq(user_id))
            .one(self.db)
            .await?
            .ok_or(DirectionServiceError::DirectionNotFound())?;

        direction.delete(self.db).await?;

        Ok(())
    }
}
