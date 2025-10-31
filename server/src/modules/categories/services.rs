use super::schemas::{CategoryCreatePayload, CategoryReply};
use crate:: {
  database::{Connection, Id},
  errors::{Error, Result}
};

pub async fn create_category(connection: &Connection, payload: CategoryCreatePayload, owner_id: Id) -> Result<Id> {
  let id = sqlx::query(
    r#"
      INSERT INTO `categories`
        (`name`, `parent_id`, `owner_id`)
      VALUES
        (?, ?, ?)
    "#,
  )
  .bind(&payload.name)
  .bind(&payload.parent_id)
  .bind(&owner_id)
  .execute(connection)
  .await
  .map_err(|_| Error::FailToCreate {
    name: "category".to_string()
  })?
  .last_insert_rowid();

  Ok(id as Id)
}

pub async fn get_all_categories(connection: &Connection, owner_id: Id, offset: u32, limit: u32) -> Result<Vec<CategoryReply>> {
  sqlx::query_as::<_, CategoryReply>(
    r#"
      SELECT
        `categories`.*
      FROM `categories`
      WHERE `categories`.`owner_id` = ?
      OFFSET ?
      LIMIT ?
    "#,
  )
  .bind(owner_id)
  .bind(offset)
  .bind(limit)
  .fetch_all(connection)
  .await
  .map_err(|_| Error::FailToFetchAll {
    name: "category".to_string()
  })
}

pub async fn get_all_sub_categories(connection: &Connection, category_id: Id, offset: u32, limit: u32) -> Result<Vec<CategoryReply>> {
  sqlx::query_as::<_, CategoryReply>(
    r#"
      SELECT
        `categories`.*
      FROM `categories`
      WHERE `categories`.`parent_id` = ?
      OFFSET ?
      LIMIT ?
    "#,
  )
  .bind(category_id)
  .bind(offset)
  .bind(limit)
  .fetch_all(connection)
  .await
  .map_err(|_| Error::FailToFetchAll {
    name: "sub-category".to_string()
  })
}