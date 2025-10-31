use super::schemas::{BusinessCreatePayload, BusinessReply};
use crate::database::{Connection, Id};
use crate::errors::{Error, Result};


pub async fn create_business(
  connection: &Connection,
  payload: BusinessCreatePayload,
  owner_id: Id,
) -> Result<Id> {
  let id = sqlx::query(
    r#"
      INSERT INTO `businesses`
        (`name`, `owner_id`)
      VALUES
        (?, ?)
    "#,
  )
  .bind(&payload.name)
  .bind(&owner_id)
  .execute(connection)
  .await
  .map_err(|_| Error::FailToCreate {
    name: "business".to_string()
  })?
  .last_insert_rowid();

  Ok(id as Id)
}

pub async fn get_business(connection: &Connection, business_id: Id) -> Result<BusinessReply> {
  sqlx::query_as::<_, BusinessReply>(
    r#"
      SELECT
        `businesses`.*
      FROM `businesses`
      WHERE `businesses`.`id` = ?
    "#,
  )
  .bind(&business_id)
  .fetch_one(connection)
  .await
  .map_err(|_| Error::FailToFetch {
    name: "business".to_string()
  })
}

pub async fn get_all_businesses(connection: &Connection, owner_id: Id) -> Result<Vec<BusinessReply>> {
  sqlx::query_as::<_, BusinessReply>(
    r#"
      SELECT
        `businesses`.*
      FROM `businesses`
      WHERE `businesses`.`owner_id` = ?
    "#,
  )
  .bind(&owner_id)
  .fetch_all(connection)
  .await
  .map_err(|_| Error::FailToFetchAll {
    name: "business".to_string()
  })
}