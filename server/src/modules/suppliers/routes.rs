use super::controllers::{create_supplier_handler, get_all_suppliers_handler};
use axum::{routing, Router};

pub fn supplier_routes() -> Router {
  Router::new()
    .route("/", routing::post(create_supplier_handler))
    .route("/", routing::get(get_all_suppliers_handler))
}


pub fn supplier_admin_routes() -> Router {
  Router::new()
}