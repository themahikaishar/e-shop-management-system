use super::controllers::{create_category_handler, get_all_categories_handler, get_all_sub_categories_handler};
use axum::{routing, Router};

pub fn category_routes() -> Router {
  Router::new()
  .route("/", routing::post(create_category_handler))
  .route("/", routing::get(get_all_categories_handler))
  .route("/sub/:category_id", routing::get(get_all_sub_categories_handler))
}


pub fn category_admin_routes() -> Router {
  Router::new()
}