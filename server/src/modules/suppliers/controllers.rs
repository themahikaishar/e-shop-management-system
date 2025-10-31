use super::schemas::{SupplierCreatePayload, SupplierReply};
use crate::{
  database,
  errors::Result,
  middlewares::AuthContext,
  modules::app::{CreateReply, Reply}
};
use axum::Json;

///
/// 
/// 
/// 
pub async fn create_supplier_handler(
  auth_context: AuthContext,
  Json(payload): Json<SupplierCreatePayload>
) -> Result<Json<Reply<CreateReply>>> {
  let connection = database::connection().await?;

  let supplier_id = super::services::create_supplier(&connection, payload, auth_context.owner_id.unwrap()).await?;

  let body = Reply::new()
    .success(true)
    .data(CreateReply { id: supplier_id });

  Ok(Json(body))
}

///
/// 
/// 
/// 
pub async fn get_all_suppliers_handler(
  auth_context: AuthContext,
) -> Result<Json<Reply<Vec<SupplierReply>>>> {
  let connection = database::connection().await?;

  let suppliers = super::services::get_all_suppliers(&connection, auth_context.owner_id.unwrap(), 0, 1000).await?;

  let body = Reply::new()
    .success(true)
    .data(suppliers);

  Ok(Json(body))
}