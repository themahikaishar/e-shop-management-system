use crate::database::{Id};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct BusinessModel {
    pub id: Id,
    pub name: String,
    pub owner_id: Id,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct BusinessCreatePayload {
    pub name: String
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct BusinessReply {
    pub id: Id,
    pub name: String,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct BusinessByBusinessIdParams {
    pub business_id: Id,
}