use crate::database::Id;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct LoginPayload {
    pub owner_id: Id,
    pub email: String,
    pub password: String,
}


#[derive(Serialize, Deserialize, Debug)]
pub struct AuthReply {
    pub token: String,
    pub owner_id: String,
}