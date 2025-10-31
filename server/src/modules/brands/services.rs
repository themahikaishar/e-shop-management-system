use super::schemas::{BrandCreatePayload, BrandReply};
use crate::{
  database::{Connection, Id},
  errors::{Error, Result}
};


pub async fn create_brand(connection: &Connection, payload: BrandCreatePayload, owner_id: Id) -> Result<Id> {
  let id = sqlx::query(
    r#"
      INSERT INTO `brands`
        (`name`, `owner_id`)
      VALUES
        (?, ?)
    "#,
  )
  .bind(&payload.name)
  .bind(owner_id)
  .execute(connection)
  .await
  .map_err(|_| Error::FailToCreate {
    name: "brand".to_string()
  })?
  .last_insert_rowid();

  Ok(id as Id)
}

pub async fn get_all_brands(connection: &Connection, owner_id: Id) -> Result<Vec<BrandReply>> {
  sqlx::query_as::<_, BrandReply>(
    r#"
      SELECT
        `brands`.*
      FROM `brands`
      WHERE `brands`.`owner_id` = ?
    "#,
  )
  .bind(&owner_id)
  .fetch_all(connection)
  .await
  .map_err(|_| Error::FailToFetchAll {
    name: "brand".to_string()
  })
}