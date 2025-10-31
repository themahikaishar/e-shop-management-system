use super::controllers::{create_sell_handler, get_sold_products_handler, get_all_sells_handler};
use axum::{routing, Router};

pub fn sell_routes() -> Router {
  Router::new()
    .route("/", routing::post(create_sell_handler))
    .route("/", routing::get(get_all_sells_handler))
    .route("/:sell_id", routing::get(get_sold_products_handler))
}


pub fn sell_admin_routes() -> Router {
  Router::new()
}