use super::schemas::{SellCreateHandlerPayload, SellReply, SoldProductHandlerReply, SellBySellIdParams};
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
pub async fn create_sell_handler(
  auth_context: AuthContext,
  Json(payload): Json<SellCreateHandlerPayload>
) -> Result<Json<Reply<CreateReply>>> {
  let connection = database::connection().await?;

  let sell_id = super::services::create_sell(&connection, payload.sell, auth_context.owner_id.unwrap()).await?;

  for product in payload.products.iter() {
    super::services::create_sold_product(&connection, product.clone(), sell_id).await?;
  }

  let body = Reply::new()
    .success(true)
    .data(CreateReply { id: sell_id });

  Ok(Json(body))
}

///
/// 
/// 
/// 
pub async fn get_all_sells_handler(
  auth_context: AuthContext,
) -> Result<Json<Reply<Vec<SellReply>>>> {
  let connection = database::connection().await?;

  let sells = super::services::get_all_sells(&connection, auth_context.owner_id.unwrap(), 0, 1000).await?;

  let body = Reply::new()
    .success(true)
    .data(sells);

  Ok(Json(body))
}


///
/// 
/// 
/// 
pub async fn get_sold_products_handler(
  _auth_context: AuthContext,
  Path(params): Path<SellBySellIdParams>,
) -> Result<Json<Reply<SoldProductHandlerReply>>> {
  let connection = database::connection().await?;

  let sell = super::services::get_sell(&connection, params.sell_id).await?;
  let products = super::services::get_all_sold_products(&connection, params.sell_id).await?;

  let body = Reply::new()
    .success(true)
    .data(SoldProductHandlerReply {
      sell,
      products
    });

  Ok(Json(body))
}