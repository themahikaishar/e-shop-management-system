use crate::database::{Id, Integer, Float, Date};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct PurchaseModel {
    pub id: Id,
    pub supplier_id: Id,
    pub created_at: Date,
    pub owner_id: Id,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct PurchasedProductModel {
    pub id: Id,
    pub purchase_id: Id,
    pub product_id: Id,
    pub buying_price: Id,
    pub quantity: Integer,
    pub created_at: Date,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Clone, Debug)]
pub struct PurchaseCreatePayload {
    pub supplier_id: Id,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Clone, Debug)]
pub struct PurchasedProductCreatePayload {
    // pub purchase_id: Id,
    pub product_id: Id,
    pub buying_price: Float,
    pub quantity: Integer,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Clone, Debug)]
pub struct PurchaseCreateHandlerPayload {
    pub purchase: PurchaseCreatePayload,
    pub products: Vec<PurchasedProductCreatePayload>,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct PurchaseByPurchaseIdParams {
    pub purchase_id: Id,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct PurchaseReply {
    pub id: Id,
    pub supplier_id: Id,
    pub supplier: Option<String>,
    pub created_at: Date,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct PurchasedProductReply {
    pub id: Id,
    pub name: String,
    pub barcode: Option<String>, // TODO: not option
    pub price: Float,

    pub buying_price: Float,
    pub quantity: Integer,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct PurchasedProductHandlerReply {
    pub purchase: PurchaseReply,
    pub products: Vec<PurchasedProductReply>,
}