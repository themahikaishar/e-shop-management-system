use crate::database::{Id, Integer, Float, Date};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct SellModel {
    pub id: Id,
    pub fixed: Float,
    pub discount: Float,
    pub created_at: Date,
    // pub customer_id: Id,
    pub owner_id: Id,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct SoldProductModel {
    pub id: Id,
    pub sell_id: Id,
    pub product_id: Id,
    pub quantity: Integer,
    pub fixed: Float,
    pub discount: Float,
    pub created_at: Date,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Clone, Debug)]
pub struct SellCreatePayload {
    pub fixed: Float,
    pub discount: Float,
}
#[derive(Serialize, Deserialize, sqlx::FromRow, Clone, Debug)]
pub struct SoldProductCreatePayload {
    // pub sell_id: Id,
    pub product_id: Id,
    pub quantity: Integer,
    pub fixed: Float,
    pub discount: Float,
}
#[derive(Serialize, Deserialize, sqlx::FromRow,Clone, Debug)]
pub struct SellCreateHandlerPayload {
    pub sell: SellCreatePayload,
    pub products: Vec<SoldProductCreatePayload>
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct SellByOwnerIdParams {
    pub owner_id: Id,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct SellBySellIdParams {
    pub sell_id: Id,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct SellReply {
    pub id: Id,
    pub fixed: Float,
    pub discount: Float,
    pub created_at: Float,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct SoldProductReply {
    pub name: String,
    pub barcode: String,
    pub price: Float,
    
    pub id: Id,
    pub product_id: Id,
    pub quantity: Integer,
    pub fixed: Float,
    pub discount: Float,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct SoldProductHandlerReply {
    pub sell: SellReply,
    pub products: Vec<SoldProductReply>,
}