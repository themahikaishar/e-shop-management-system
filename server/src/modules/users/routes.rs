use super::controllers::{create_user_handler, get_user_handler, get_all_users_handler};
use axum::{routing, Router};

pub fn user_routes() -> Router {
  Router::new()
    .route("/", routing::get(get_all_users_handler))
    .route("/:user_id", routing::get(get_user_handler))
}


pub fn user_admin_routes() -> Router {
  Router::new()
    .route("/", routing::post(create_user_handler))
}