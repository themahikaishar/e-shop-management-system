use super::schemas::{SellCreatePayload, SoldProductCreatePayload, SellReply, SoldProductReply};
use crate::{
  database::{Connection, Id},
  errors::{Error, Result}
};

pub async fn create_sell(connection: &Connection, payload: SellCreatePayload, owner_id: Id) -> Result<Id> {
  let id = sqlx::query(
    r#"
      INSERT INTO `sells`
        (`fixed`, `discount`, `owner_id`)
      VALUES (?, ?, ?)
    "#,
  )
  .bind(&payload.fixed)
  .bind(&payload.discount)
  .bind(&owner_id)
  .execute(connection)
  .await
  .map_err(|_| Error::FailToCreate {
    name: "sell".to_string()
  })?
  .last_insert_rowid();

  Ok(id as Id)
}

pub async fn create_sold_product(connection: &Connection, payload: SoldProductCreatePayload, sell_id: Id) -> Result<Id> {
  let id = sqlx::query(
    r#"
      INSERT INTO `sold_products`
        (`sell_id`, `product_id`, `quantity`, `fixed`, `discount`)
      VALUES (?, ?, ?, ?, ?)
    "#,
  )
  .bind(&sell_id)
  .bind(&payload.product_id)
  .bind(&payload.quantity)
  .bind(&payload.fixed)
  .bind(&payload.discount)
  .execute(connection)
  .await
  .map_err(|_| Error::FailToCreate {
    name: "sold_product".to_string()
  })?
  .last_insert_rowid();

  Ok(id as Id)
}

pub async fn get_all_sells(connection: &Connection, owner_id: Id, offset: u32, limit: u32) -> Result<Vec<SellReply>> {
  sqlx::query_as::<_, SellReply>(
    r#"
      SELECT *
      FROM `sells`
      WHERE `sells`.`owner_id` = ?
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
    name: "sell".to_string()
  })
}

pub async fn get_all_sold_products(connection: &Connection, sell_id: Id) -> Result<Vec<SoldProductReply>> {
  sqlx::query_as::<_, SoldProductReply>(
    r#"
      SELECT
        `products`.`name` as `name`,
        `products`.`barcode` as `barcode`,
        `products`.`price` as `price`,
        
        `sold_products`.`id` as `id`,
        `sold_products`.`product_id` as `product_id`,
        `sold_products`.`quantity` as `quantity`,
        `sold_products`.`fixed` as `fixed`,
        `sold_products`.`discount` as `discount`
      FROM `sold_products`
      LEFT JOIN `products`
        ON `sold_products`.`product_id` = `products`.`id`
      WHERE `sold_products`.`sell_id` = ?
    "#,
  )
  .bind(&sell_id)
  .fetch_all(connection)
  .await
  .map_err(|_| Error::FailToFetchAll {
    name: "sold_product".to_string()
  })
}


pub async fn get_sell(connection: &Connection, sell_id: Id) -> Result<SellReply> {
  sqlx::query_as::<_, SellReply>(
    r#"
      SELECT *
      FROM `sells`
      WHERE `sells`.`id` = ?
    "#,
  )
  .bind(&sell_id)
  .fetch_one(connection)
  .await
  .map_err(|_| Error::FailToFetch {
    name: "sell".to_string()
  })
}