use super::schemas::{BusinessCreatePayload, BusinessReply, BusinessByBusinessIdParams};
use crate::{
  database,
  errors::{Error, Result},
  middlewares::AuthContext,
  modules::app::{CreateReply, Reply}
};
use axum::{extract::Path, Json};

///
///
/// 
pub async fn create_business_handler(
  auth_context: AuthContext,
  Json(payload): Json<BusinessCreatePayload>
) -> Result<Json<Reply<CreateReply>>> {
  if !auth_context.is_admin() {
    return Err(Error::AdminRequired);
  }

  let connection = database::connection().await?;

  let business_id = super::services::create_business(&connection, payload, auth_context.owner_id.unwrap()).await?;

  let body = Reply::new()
    .success(true)
    .data(CreateReply { id: business_id });

  Ok(Json(body))
}

/// 
/// 
/// 
pub async fn get_all_businesses_handler(
  auth_context: AuthContext
) -> Result<Json<Reply<Vec<BusinessReply>>>> {
  let connection = database::connection().await?;

  let businesses = super::services::get_all_businesses(&connection, auth_context.owner_id.unwrap()).await?;

  let body = Reply::new()
    .success(true)
    .data(businesses);

  Ok(Json(body))
}


/// 
/// 
/// 
pub async fn get_business_handler(
  _auth_context: AuthContext,
  Path(params): Path<BusinessByBusinessIdParams>,
) -> Result<Json<Reply<BusinessReply>>> {
  let connection = database::connection().await?;

  let business = super::services::get_business(&connection, params.business_id).await?;

  let body = Reply::new()
    .success(true)
    .data(business);

  Ok(Json(body))
}