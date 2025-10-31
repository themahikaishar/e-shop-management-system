use super::schemas::{PurchaseCreateHandlerPayload, PurchaseReply, PurchasedProductHandlerReply, PurchaseByPurchaseIdParams};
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
pub async fn create_purchase_handler(
  auth_context: AuthContext,
  Json(payload): Json<PurchaseCreateHandlerPayload>
) -> Result<Json<Reply<CreateReply>>> {
  let connection = database::connection().await?;

  let purchase_id = super::services::create_purchase(&connection, payload.purchase, auth_context.owner_id.unwrap()).await?;

  for product in payload.products.iter() {
    super::services::create_purchased_product(&connection, product.clone(), purchase_id).await?;
  }

  let body = Reply::new()
    .success(true)
    .data(CreateReply { id: purchase_id });

  Ok(Json(body))
}

///
/// 
/// 
/// 
pub async fn get_all_purchases_handler(
  auth_context: AuthContext
) -> Result<Json<Reply<Vec<PurchaseReply>>>> {
  let connection = database::connection().await?;

  let purchases = super::services::get_all_purchases(&connection, auth_context.owner_id.unwrap(), 0, 1000).await?;

  let body = Reply::new()
    .success(true)
    .data(purchases);

  Ok(Json(body))
}


///
/// 
/// 
/// 
pub async fn get_purchased_products_handler(
  _auth_context: AuthContext,
  Path(params): Path<PurchaseByPurchaseIdParams>,
) -> Result<Json<Reply<PurchasedProductHandlerReply>>> {
  let connection = database::connection().await?;

  let purchase = super::services::get_purchase(&connection, params.purchase_id).await?;
  let products = super::services::get_all_purchased_products(&connection, params.purchase_id).await?;
  
  let body = Reply::new()
    .success(true)
    .data(PurchasedProductHandlerReply {
        purchase,
        products
    });

  Ok(Json(body))
}