use super::controllers::{create_business_handler, get_all_businesses_handler, get_business_handler};
use axum::{routing, Router};

pub fn business_routes() -> Router {
  Router::new()
    .route("/", routing::get(get_all_businesses_handler))
    .route("/:business_id", routing::get(get_business_handler))
}


pub fn business_admin_routes() -> Router {
  Router::new()
    .route("/", routing::post(create_business_handler))
}