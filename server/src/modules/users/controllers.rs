use super::schemas::{UserCreatePayload, UserReply, UserByUserIdParams};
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
pub async fn create_user_handler(
  auth_context: AuthContext,
  Json(payload): Json<UserCreatePayload>
) -> Result<Json<Reply<CreateReply>>> {
  if !auth_context.is_admin() {
    return Err(Error::AdminRequired);
  }

  let connection = database::connection().await?;

  let user_id = super::services::create_user(&connection, payload, auth_context.owner_id.unwrap()).await?;

  let body = Reply::new()
    .success(true)
    .data(CreateReply { id: user_id });

  Ok(Json(body))
}


/// 
/// 
/// 
pub async fn get_all_users_handler(
  auth_context: AuthContext,
) -> Result<Json<Reply<Vec<UserReply>>>> {
  let connection = database::connection().await?;

  let users = super::services::get_all_users(&connection, auth_context.owner_id.unwrap()).await?;

  let body = Reply::new()
    .success(true)
    .data(users);

  Ok(Json(body))
}


/// get_user_handler
/// 
/// 
/// 
pub async fn get_user_handler(
  _auth_context: AuthContext,
  Path(params): Path<UserByUserIdParams>,
) -> Result<Json<Reply<UserReply>>> {
  let connection = database::connection().await?;

  let user = super::services::get_user(&connection, params.user_id).await?;

  let body = Reply::new()
    .success(true)
    .data(user);

  Ok(Json(body))
}