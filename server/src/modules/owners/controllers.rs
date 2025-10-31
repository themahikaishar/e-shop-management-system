use super::schemas::{OwnerCreatePayload, OwnerReply};
use crate::{
  database,
  errors::{Error, Result},
  middlewares::AuthContext,
  modules::app::{CreateReply, Reply}
};
use axum::Json;

///
///
/// 
pub async fn create_owner_handler(
  auth_context: AuthContext,
  Json(payload): Json<OwnerCreatePayload>
) -> Result<Json<Reply<CreateReply>>> {
  println!("Again 1");
  if !auth_context.is_admin() {
    return Err(Error::AdminRequired);
  }

  let connection = database::connection().await?;

  let owner_id = super::services::create_owner(&connection, payload).await?;

  let body = Reply::new()
    .success(true)
    .data(CreateReply { id: owner_id });

  Ok(Json(body))
}


/// 
/// 
/// 
pub async fn get_owner_handler(
  auth_context: AuthContext,
) -> Result<Json<Reply<OwnerReply>>> {
  let connection = database::connection().await?;

  let owner = super::services::get_owner(&connection, auth_context.owner_id.unwrap()).await?;

  let body = Reply::new()
    .success(true)
    .data(owner);

  Ok(Json(body))
}