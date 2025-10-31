use crate::database::Id;
use axum::{
    http::StatusCode, 
    response::{IntoResponse, Response}
};
use serde::Serialize;

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, Clone, Serialize)]
pub enum Error {
    // Database
    DatabaseFailToConnect,

    // Database Action
    FailToCreate { name: String },
    FailToFetch { name: String },
    FailToFetchAll { name: String },
    NotFound { name: String, id: Id },

    // Auth
    LoginFail,

    // Token
    AuthFailNoAuthToken,
    AuthFailTokenWrongFormat,
    
    // Cookie
    OwnerIdCookieIsMissing,
    
    // Admin Action
    AdminRequired,


    // 
    None,
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        // TODO: logger (into error)

        // placeholder for stroing ther error inside.
        let mut response = StatusCode::INTERNAL_SERVER_ERROR.into_response();

        response.extensions_mut().insert(self);

        response
    }
}

impl Error {
    pub fn client_error(&self) -> (StatusCode, ClientError) {
        match self {
            Error::LoginFail => (StatusCode::FORBIDDEN, ClientError::LoginFail),

            // Auth
            Error::AuthFailNoAuthToken | Error::AuthFailTokenWrongFormat => (StatusCode::FORBIDDEN, ClientError::NoAuth),

            Error::AdminRequired => (StatusCode::FORBIDDEN, ClientError::AccessDeny),

            // Fallback
            _ => (StatusCode::INTERNAL_SERVER_ERROR, ClientError::ServerError),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub enum ClientError {
    LoginFail,
    NoAuth,
    AccessDeny,
    InvalidParams,
    ServerError,
}

impl std::string::ToString for ClientError {
    fn to_string(&self) -> String {
        match self {
            ClientError::LoginFail => "LoginFail".to_string(),
            ClientError::NoAuth => "NoAuth".to_string(),
            ClientError::AccessDeny => "AccessDeny".to_string(),
            ClientError::InvalidParams => "InvalidParams".to_string(),
            ClientError::ServerError => "ServerError".to_string(),
        }
    }
}