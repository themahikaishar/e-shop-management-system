use crate:: {
  constances::{COOKIE_AUTH_TOKEN, COOKIE_OWNER_ID},
  database::Id,
  modules::users::schemas::UserRoles,
  errors::{Error, Result},
  libs::token
};
use http::request::Parts;
use axum::{
  async_trait,
  extract::{FromRequestParts, Request},
  // http::request::Next,
  middleware::Next,
  response::Response
};
use tower_cookies::{Cookies, Cookie};


#[derive(Clone)]
pub struct AuthContext {
  pub role: UserRoles,
  pub user_id: Id,
  pub owner_id: Option<Id>
}

impl AuthContext {
  pub fn is_admin(&self) -> bool {
    self.role == UserRoles::Admin
  }

}

pub async fn auth_context_resolver(
  cookies: Cookies,
  mut req: Request,
  next: Next
) -> Result<Response> {
  let auth_token = req
    .headers()
    .get("authorization")
    .ok_or(Error::AuthFailNoAuthToken)
    .map(|value| value.to_str().unwrap_or("").to_string());

  let owner_id = cookies
        .get(COOKIE_OWNER_ID)
        .map(|c| c.value().to_string().parse::<Id>().ok())
        .unwrap_or(Some(1));

    let auth_context = match auth_token.and_then(|value| token::parse_token(&value)) {
      Ok((role, user_id, _exp, _sign)) => {
        // TODO: validate exp and sign
        
        let role = role.parse::<UserRoles>().map_err(|_| Error::AuthFailTokenWrongFormat)?;

println!("auth context");
        Ok(AuthContext { role, user_id, owner_id})
      }
      Err(e) => Err(e)
    };

    

    if auth_context.is_err() {
      println!("error");
      cookies.remove(Cookie::from(COOKIE_AUTH_TOKEN));
    }

    req.extensions_mut().insert(auth_context);

    Ok(next.run(req).await)
}

#[async_trait]
impl<S: Send+ Sync> FromRequestParts<S> for AuthContext {
  type Rejection = Error;

  async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self> {
    parts
      .extensions
      .get::<Result<AuthContext>>()
      .ok_or(Error::AuthFailNoAuthToken)?
      .clone()
  }
}