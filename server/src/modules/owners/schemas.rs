use crate::database::{Id, Date};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct OwnerModel {
    pub id: Id,
    pub name: String,
    pub domain: String,
    pub created_at: Date
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct OwnerCreatePayload {
    pub name: String,
    pub domain: String,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct OwnerReply {
    pub name: String,
    pub domain: String
}