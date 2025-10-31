use super::schemas::{PurchaseCreatePayload, PurchasedProductCreatePayload, PurchaseReply, PurchasedProductReply};
use crate::{
  database::{Connection, Id},
  errors::{Error, Result}
};

pub async fn create_purchase(connection: &Connection, payload: PurchaseCreatePayload, owner_id: Id) -> Result<Id> {
  let id = sqlx::query(
    r#"
      INSERT INTO `purchases`
        (`supplier`, `owner_id`)
      VALUES (?, ?)
    "#,
  )
  .bind(&payload.supplier_id)
  .bind(&owner_id)
  .execute(connection)
  .await
  .map_err(|_| Error::FailToCreate {
    name: "purchase".to_string()
  })?
  .last_insert_rowid();

  Ok(id as Id)
}

pub async fn create_purchased_product(connection: &Connection, payload: PurchasedProductCreatePayload, purchase_id: Id) -> Result<Id> {
  let id = sqlx::query(
    r#"
      INSERT INTO `purchased_products`
        (`purchase_id`, `product_id`, `buying_price`, `quantity`)
      VALUES (?, ?, ?, ?)
    "#,
  )
  .bind(&purchase_id)
  .bind(&payload.product_id)
  .bind(&payload.buying_price)
  .bind(&payload.quantity)
  .execute(connection)
  .await
  .map_err(|_| Error::FailToCreate {
    name: "purchased_product".to_string()
  })?
  .last_insert_rowid();

  Ok(id as Id)
}

pub async fn get_all_purchases(connection: &Connection, owner_id: Id, offset: u32, limit: u32) -> Result<Vec<PurchaseReply>> {
  sqlx::query_as::<_, PurchaseReply>(
    r#"
      SELECT
        `purchases`.`id` as `id`,
        `purchases`.`supplier_id` as `supplier_id`,
        `purchases`.`created_at` as `created_at`,
        `suppliers`.`name` as `supplier`
      FROM `purchases`
      LEFT JOIN `suppliers`
        ON `purchases`.`supplier_id` = `suppliers`.`id`
      WHERE `purchases`.`owner_id` = ?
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
    name: "purchase".to_string()
  })
}

pub async fn get_all_purchased_products(connection: &Connection, purchase_id: Id) -> Result<Vec<PurchasedProductReply>> {
  sqlx::query_as::<_, PurchasedProductReply>(
    r#"
      SELECT
        `products`.`name` as `name`,
        `products`.`barcode` as `barcode`,
        `products`.`price` as `price`,

        `purchased_products`.`id` as `id`,
        `purchased_products`.`product_id` as `product_id`,
        `purchased_products`.`buying_price` as `buying_price`,
        `purchased_products`.`quantity` as `quantity`,
      FROM `purchased_products`
      LEFT JOIN `products`
        ON `purchased_products`.`product_id` = `products`.`id`
      WHERE `purchased_products`.`purchase_id` = ?
    "#,
  )
  .bind(&purchase_id)
  .fetch_all(connection)
  .await
  .map_err(|_| Error::FailToFetchAll {
    name: "purchased_product".to_string()
  })
}


pub async fn get_purchase(connection: &Connection, purchase_id: Id) -> Result<PurchaseReply> {
  sqlx::query_as::<_, PurchaseReply>(
    r#"
      SELECT
        `purchases`.`id` as `id`,
        `purchases`.`supplier_id` as `supplier_id`,
        `purchases`.`created_at` as `created_at`,
        `suppliers`.`name` as `supplier`
      FROM `purchases`
      LEFT JOIN `suppliers`
        ON `purchases`.`supplier_id` = `suppliers`.`id`
      WHERE `purchases`.`id` = ?
    "#,
  )
  .bind(&purchase_id)
  .fetch_one(connection)
  .await
  .map_err(|_| Error::FailToFetch {
    name: "purchase".to_string()
  })
}