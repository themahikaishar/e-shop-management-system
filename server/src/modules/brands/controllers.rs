use super::schemas::{BrandCreatePayload, BrandReply};
use crate::{
  database, errors::Result,
  middlewares::AuthContext,
  modules::app::{CreateReply, Reply}
};
use axum::Json;

/// 
/// 
/// 
/// 
pub async fn create_brand_handler(
  auth_context: AuthContext,
  Json(payload): Json<BrandCreatePayload>
) -> Result<Json<Reply<CreateReply>>> {
  let connection = database::connection().await?;

  let brand_id = super::services::create_brand(&connection, payload, auth_context.owner_id.unwrap()).await?;

  let body = Reply::new()
    .success(true)
    .data(CreateReply { id: brand_id });

  Ok(Json(body))
}

///
/// 
/// 
/// 
pub async fn get_all_brands_handler(
  auth_context: AuthContext
) -> Result<Json<Reply<Vec<BrandReply>>>> {
  let connection = database::connection().await?;

  let brands = super::services::get_all_brands(&connection, auth_context.owner_id.unwrap()).await?;

  let body = Reply::new()
    .success(true)
    .data(brands);

  Ok(Json(body))
}