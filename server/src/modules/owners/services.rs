use super::schemas::{OwnerCreatePayload, OwnerReply};
use crate::database::{Connection, Id};
use crate::errors::{Error, Result};


pub async fn create_owner(
  connection: &Connection,
  payload: OwnerCreatePayload,
) -> Result<Id> {
  let id = sqlx::query(
    r#"
      INSERT INTO `owners`
        (`name`, `domain`)
      VALUES
        (?, ?)
    "#,
  )
  .bind(&payload.name)
  .bind(&payload.domain)
  .execute(connection)
  .await
  .map_err(|_| Error::FailToCreate {
    name: "owner".to_string()
  })?
  .last_insert_rowid();

  Ok(id as Id)
}

pub async fn get_owner(connection: &Connection, owner_id: Id) -> Result<OwnerReply> {
  sqlx::query_as::<_, OwnerReply>(
    r#"
      SELECT
        `owners`.*
      FROM `owners`
      WHERE `owners`.`id` = ?
    "#,
  )
  .bind(owner_id)
  .fetch_one(connection)
  .await
  .map_err(|_| Error::FailToFetch {
    name: "owner".to_string()
  })
}