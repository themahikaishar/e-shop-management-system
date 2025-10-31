use super::controllers::{login_handler};
use axum::{routing, Router};

pub fn auth_routes() -> Router {
  Router::new()
  .route("/", routing::post(login_handler))
}


pub fn auth_admin_routes() -> Router {
  Router::new()
}