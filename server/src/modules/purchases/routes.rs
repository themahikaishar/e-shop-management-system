use super::controllers::{create_purchase_handler, get_purchased_products_handler, get_all_purchases_handler};
use axum::{routing, Router};

pub fn purchase_routes() -> Router {
  Router::new()
    .route("/", routing::post(create_purchase_handler))
    .route("/", routing::get(get_all_purchases_handler))
    .route("/:purchase_id", routing::get(get_purchased_products_handler))
}


pub fn purchase_admin_routes() -> Router {
  Router::new()
}