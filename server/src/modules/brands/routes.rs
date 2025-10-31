use super::controllers::{create_brand_handler, get_all_brands_handler};
use axum::{routing, Router};

pub fn brand_routes() -> Router {
  Router::new()
    .route("/", routing::post(create_brand_handler))
    .route("/", routing::get(get_all_brands_handler))
}


pub fn brand_admin_routes() -> Router {
  Router::new()
}