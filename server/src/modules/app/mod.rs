use crate::database::Id;
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Reply<T> {
  success: bool,
  data: Option<T>,
  navigation: Option<NavigationReply>,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct CreateReply {
  pub id: Id
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct NavigationReply {
  pub skip: usize,
  pub limit: usize,
}

impl<T> Reply<T> {
  pub fn new() -> Self {
      Self {
          success: false,
          data: None,
          navigation: None,
      }
  }

  pub fn success(mut self, success: bool) -> Self {
      self.success = success;

      self
  }

  pub fn data(mut self, data: T) -> Self {
      self.data = Some(data);

      self
  }

  pub fn navigation(mut self, navigation: NavigationReply) -> Self {
      self.navigation = Some(navigation);

      self
  }
}