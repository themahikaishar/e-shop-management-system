use crate::database::{Id, Date, Bool, Float};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct ProductModel {
    pub id: Id,
    pub name: String,
    pub barcode: Option<String>,
    pub price: Float,
    pub category_id: Option<Id>,
    pub brand_id: Option<Id>,
    pub is_for_sell: Bool,
    pub is_disabled: Bool,
    pub created_at: Date,
    pub updated_at: Date,
    pub owner_id: Id,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct ProductCreatePayload {
    pub name: String,
    pub barcode: Option<String>,
    pub price: Float,
    pub category_id: Option<Id>,
    pub brand_id: Option<Id>,
    pub is_for_sell: Bool,
    pub is_disabled: Bool,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct ProductByOwnerId {
    pub owner_id: Id,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct ProductByProductIdParams {
    pub product_id: Id
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct ProductReply {
    pub id: Id,
    pub name: String,
    pub barcode: Option<String>,
    pub price: Float,
    pub category: Option<String>,
}