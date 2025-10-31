use super::schemas::{UserCreatePayload, UserReply};
use crate::{
  database::{Connection, Id},
  errors::{Error, Result}
};


pub async fn create_user(connection: &Connection, payload: UserCreatePayload, owner_id: Id) -> Result<Id> {
  let id = sqlx::query(
    r#"
      INSERT INTO `users`
        (`role`, `name`, `email`, `password`, `owner_id`)
      VALUES
        (?, ?, ?, ?, ?)
    "#,
  )
  .bind(&payload.role.to_string())
  .bind(&payload.name)
  .bind(&payload.email)
  .bind(&payload.password)
  .bind(&owner_id)
  .execute(connection)
  .await
  .map_err(|_| Error::FailToCreate {
    name: "user".to_string()
  })?
  .last_insert_rowid();

  Ok(id as Id)
}

pub async fn get_all_users(connection: &Connection, owner_id: Id) -> Result<Vec<UserReply>> {
  sqlx::query_as::<_, UserReply>(
    r#"
      SELECT
        `users`.*
      FROM `users`
      WHERE `users`.`owner_id` = ?
    "#,
  )
  .bind(&owner_id)
  .fetch_all(connection)
  .await
  .map_err(|_| Error::FailToFetchAll {
    name: "user".to_string()
  })
}

pub async fn get_user(connection: &Connection, user_id: Id) -> Result<UserReply> {
  sqlx::query_as::<_, UserReply>(
    r#"
      SELECT
        `users`.*
      FROM `users`
      WHERE `users`.`user_id` = ?
    "#,
  )
  .bind(&user_id)
  .fetch_one(connection)
  .await
  .map_err(|_| Error::FailToFetch {
    name: "user".to_string()
  })
}