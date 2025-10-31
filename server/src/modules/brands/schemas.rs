use crate::database::{Id, Date};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct BrandModel {
    pub id: Id,
    pub name: String,
    pub created_at: Date,
    pub owner_id: Id,
}


#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct BrandCreatePayload {
    pub name: String,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct BrandReply {
    pub id: Id,
    pub name: String
}