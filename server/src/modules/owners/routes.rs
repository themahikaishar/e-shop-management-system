use super::controllers::{create_owner_handler, get_owner_handler};
use axum::{routing, Router};

pub fn owner_routes() -> Router {
  Router::new()
    .route("/", routing::get(get_owner_handler))
}


pub fn owner_admin_routes() -> Router {
  Router::new()
    .route("/", routing::post(create_owner_handler))
}