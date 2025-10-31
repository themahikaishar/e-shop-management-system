use crate::database::{Id, Date};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct CategoryModel {
    pub id: Id,
    pub name: String,
    pub parent_id: Option<Id>,
    pub created_at: Date,
    pub owner_id: Id,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct CategoryCreatePayload {
    pub name: String,
    pub parent_id: Option<Id>,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct SubCategoryByCategoryIdParams {
    pub category_id: Id,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct CategoryReply {
    pub id: Id,
    pub name: String,
    pub parent_id: Option<Id>
}