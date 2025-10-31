use super::controllers::{create_product_handler, get_product_handler, get_all_products_handler};
use axum::{routing, Router};

pub fn product_routes() -> Router {
  Router::new()
    .route("/", routing::post(create_product_handler))
    .route("/", routing::get(get_all_products_handler))
    .route("/:product_id", routing::get(get_product_handler))
}


pub fn product_admin_routes() -> Router {
  Router::new()
}