use crate::{modules::app::Reply, errors::Error};
use axum::{
  Json, response::{Response, IntoResponse},
};
use serde_json::json;

pub async fn response_mapper(
  res: Response
) -> Response {
  let service_error = res.extensions().get::<Error>();
  let client_error = service_error.map(|err| err.client_error());

  let new_repsonse = client_error.map(|(status_code, client_error)| {

    let body = Reply::new()
      .success(false)
      .data(json!({
        "type": client_error.to_string()
      }));

    (status_code, Json(body)).into_response()
  });

  // TODO: logger

  new_repsonse.unwrap_or(res)
}