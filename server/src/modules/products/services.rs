use super::schemas::{ProductCreatePayload, ProductReply};
use crate::{
  database::{Connection, Id},
  errors::{Error, Result}
};

pub async fn create_product(connection: &Connection, payload: ProductCreatePayload, owner_id: Id) -> Result<Id> {
  let id = sqlx::query(
    r#"
      INSERT INTO `products`
        (`name`, `barcode`, `price`, `category_id`, `brand_id`, `is_for_sell`, `is_disabled`, `owner_id`)
      VALUES (?, ?,  ?, ?, ?, ?, ?, ?)
    "#,
  )
  .bind(&payload.name)
  .bind(&payload.barcode)
  .bind(&payload.price)
  .bind(&payload.category_id)
  .bind(&payload.brand_id)
  .bind(&payload.is_for_sell)
  .bind(&payload.is_disabled)
  .bind(&owner_id)
  .execute(connection)
  .await
  .map_err(|_| Error::FailToCreate {
    name: "product".to_string()
  })?
  .last_insert_rowid();

  Ok(id as Id)
}

pub async fn get_all_products(connection: &Connection, owner_id: Id, offset: u32, limit: u32) -> Result<Vec<ProductReply>> {
  sqlx::query_as::<_, ProductReply>(
    r#"
      SELECT
        `products`.`id` as `id`,
        `products`.`name` as `name,
        `products`.`barcode` as `barcode`,
        `products`.`price` as `price`,
        `categories`.`name` as `category`,
      FROM `products`
      LEFT JOIN `categories`
        ON `products`.`category_id` = `categories`.`id`
      WHERE `products`.`owner_id` = ?
      OFFSET ?
      LIMIT ?
    "#,
  )
  .bind(&owner_id)
  .bind(offset)
  .bind(limit)
  .fetch_all(connection)
  .await
  .map_err(|_| Error::FailToFetchAll {
    name: "product".to_string()
  })
}

pub async fn get_product(connection: &Connection, product_id: Id) -> Result<ProductReply> {
  sqlx::query_as::<_, ProductReply>(
    r#"
      SELECT
        `products`.`id` as `id`,
        `products`.`name` as `name,
        `products`.`barcode` as `barcode`,
        `products`.`price` as `price`,
        `categories`.`name` as `category`,
      FROM `products`
      LEFT JOIN `categories`
        ON `products`.`category_id` = `categories`.`id`
      WHERE `products`.`id` = ?
    "#,
  )
  .bind(&product_id)
  .fetch_one(connection)
  .await
  .map_err(|_| Error::FailToFetch {
    name: "product".to_string()
  })
}