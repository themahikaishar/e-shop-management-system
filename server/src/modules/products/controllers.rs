use super::schemas::{ProductCreatePayload, ProductReply, ProductByProductIdParams};
use crate::{
  database,
  errors::Result,
  middlewares::AuthContext,
  modules::app::{CreateReply, Reply}
};
use axum::{extract::Path, Json};

///
/// 
/// 
/// 
pub async fn create_product_handler(
  auth_context: AuthContext,
  Json(payload): Json<ProductCreatePayload>
) -> Result<Json<Reply<CreateReply>>> {
  let connection = database::connection().await?;

  let product_id = super::services::create_product(&connection, payload, auth_context.owner_id.unwrap()).await?;

  let body = Reply::new()
    .success(true)
    .data(CreateReply { id: product_id });

  Ok(Json(body))
}

///
/// 
/// 
/// 
pub async fn get_all_products_handler(
  auth_context: AuthContext,
) -> Result<Json<Reply<Vec<ProductReply>>>> {
  let connection = database::connection().await?;

  let products = super::services::get_all_products(&connection, auth_context.owner_id.unwrap(), 0, 1000).await?;

  let body = Reply::new()
    .success(true)
    .data(products);

  Ok(Json(body))
}


///
/// 
/// 
/// 
pub async fn get_product_handler(
  _auth_context: AuthContext,
  Path(params): Path<ProductByProductIdParams>,
) -> Result<Json<Reply<ProductReply>>> {
  let connection = database::connection().await?;

  let product = super::services::get_product(&connection, params.product_id).await?;

  let body = Reply::new()
    .success(true)
    .data(product);

  Ok(Json(body))
}