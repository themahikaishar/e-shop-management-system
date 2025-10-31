use crate::errors::Result;
use axum::{
  extract::Request,
  middleware::Next,
  response::Response
};

pub async fn auth_required(req: Request, next: Next) -> Result<Response> {
  // TODO: check is authenicated;

  Ok(next.run(req).await)
}