use crate::database::{Id, Date};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct SupplierModel {
    pub id: Id,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub location: Option<String>,
    pub created_at: Date,
    pub owner_id: Id,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct SupplierCreatePayload {
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub location: Option<String>,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct SupplierReply {
    pub id: Id,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub location: Option<String>,
}
