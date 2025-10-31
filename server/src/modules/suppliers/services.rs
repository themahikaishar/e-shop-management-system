use super::schemas::{SupplierCreatePayload, SupplierReply};
use crate::{
  database::{Connection, Id},
  errors::{Error, Result}
};


pub async fn create_supplier(connection: &Connection, payload: SupplierCreatePayload, owner_id: Id) -> Result<Id> {
  let id = sqlx::query(
    r#"
      INSERT INTO `suppliers`
        (`name`, `phone`, `email`, `location`, `owner_id`)
      VALUES
        (?, ?, ?, ?, ?)
    "#,
  )
  .bind(&payload.name)
  .bind(&payload.phone)
  .bind(&payload.email)
  .bind(&payload.location)
  .bind(&owner_id)
  .execute(connection)
  .await
  .map_err(|_| Error::FailToCreate {
    name: "supplier".to_string()
  })?
  .last_insert_rowid();

  Ok(id as Id)
}

pub async fn get_all_suppliers(connection: &Connection, owner_id: Id, offset: u32, limit: u32) -> Result<Vec<SupplierReply>> {
  sqlx::query_as::<_, SupplierReply>(
    r#"
      SELECT
        `suppliers`.*
      FROM `suppliers`
      WHERE `suppliers`.`owner_id` = ?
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
    name: "supplier".to_string()
  })
}