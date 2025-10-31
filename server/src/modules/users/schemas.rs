use crate::database::{Id, Date};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum UserRoles {
    Admin,
    Owner,
    Manager,
    Employee,
}

impl std::fmt::Display for UserRoles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::str::FromStr for UserRoles {
    type Err = ();

    fn from_str(input: &str) -> Result<UserRoles, Self::Err> {
        match input {
            "Admin" => Ok(UserRoles::Admin),
            "Owner" => Ok(UserRoles::Owner),
            "Manager" => Ok(UserRoles::Manager),
            "Employee" => Ok(UserRoles::Employee),
            _ => Err(()),
        }
    }
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct UserModel {
    pub id: Id,
    pub role: String,
    pub name: String,
    pub email: String,
    pub password: String,
    pub created_at: Date,
    pub owner_id: Id,
}

#[derive(Deserialize, Debug)]
pub struct UserCreatePayload {
    pub role: UserRoles,
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize, Debug)]
pub struct UserByUserIdParams {
    pub user_id: Id,
}


#[derive(Serialize, Deserialize, sqlx::FromRow, Debug)]
pub struct UserReply {
    pub role: String,
    pub name: String,
}
