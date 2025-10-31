use crate::middlewares::{auth_context_resolver, response_mapper};
use axum::{middleware, Router};
use tower_cookies::CookieManagerLayer;
use tower_http::cors::{Any, CorsLayer};
use http::Method;

pub mod app;

mod owners;
mod businesses;
pub mod users;

mod categories;
mod brands;
mod products;

mod suppliers;
mod purchases;

mod sells;


pub fn all_routes() -> Router {
   let cors = CorsLayer::new()
    .allow_origin(Any)
    .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
    .allow_headers(Any);


  Router::new()
    .nest("/api", api_routes())
    .nest("/api/admin", admin_api_routes())
    .layer(middleware::map_response(response_mapper))
    .layer(middleware::from_fn(auth_context_resolver))
    .layer(CookieManagerLayer::new())
    .layer(cors)
}

fn api_routes() -> Router {
  Router::new()
    .nest("/owners", owners::routes::owner_routes())
    .nest("/businesses", businesses::routes::business_routes())
    .nest("/users", users::routes::user_routes())
    .nest("/categories", categories::routes::category_routes())
    .nest("/brands", brands::routes::brand_routes())
    .nest("/products", products::routes::product_routes())
    .nest("/suppliers", suppliers::routes::supplier_routes())
    .nest("/purchases", purchases::routes::purchase_routes())
    .nest("/sells", sells::routes::sell_routes())
}

fn admin_api_routes() -> Router {
  Router::new()
    .nest("/owners", owners::routes::owner_admin_routes())
    .nest("/businesses", businesses::routes::business_admin_routes())
    .nest("/users", users::routes::user_admin_routes())
    .nest("/categories", categories::routes::category_admin_routes())
    .nest("/brands", brands::routes::brand_admin_routes())
    .nest("/products", products::routes::product_admin_routes())
    .nest("/suppliers", suppliers::routes::supplier_admin_routes())
    .nest("/purchases", purchases::routes::purchase_admin_routes())
    .nest("/sells", sells::routes::sell_admin_routes())
}