use super::schemas::{CategoryCreatePayload, CategoryReply, SubCategoryByCategoryIdParams};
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
pub async fn create_category_handler(
  auth_context: AuthContext,
  Json(payload): Json<CategoryCreatePayload>
) -> Result<Json<Reply<CreateReply>>> {
  let connection = database::connection().await?;

  let category_id = super::services::create_category(&connection, payload, auth_context.owner_id.unwrap()).await?;

  let body = Reply::new()
    .success(true)
    .data(CreateReply { id: category_id });

  Ok(Json(body))
}

/// 
/// 
/// 
pub async fn get_all_categories_handler(
  auth_context: AuthContext,
) -> Result<Json<Reply<Vec<CategoryReply>>>> {
  let connection = database::connection().await?;

  let categories = super::services::get_all_categories(&connection, auth_context.owner_id.unwrap(), 0, 1000).await?;

  let body = Reply::new()
    .success(true)
    .data(categories);

  Ok(Json(body))
}

/// get_all_sub_categories_handler
/// 
/// 
/// 
pub async fn get_all_sub_categories_handler(
  _auth_context: AuthContext,
  Path(params): Path<SubCategoryByCategoryIdParams>,
) -> Result<Json<Reply<Vec<CategoryReply>>>> {
  let connection = database::connection().await?;

  let sub_categories = super::services::get_all_sub_categories(&connection, params.category_id, 0, 1000).await?;

  let body = Reply::new()
    .success(true)
    .data(sub_categories);

  Ok(Json(body))
}