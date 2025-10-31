use crate::{
	errors::{Result, Error},
	database::Id
};
use lazy_regex::regex_captures;



/// Create Token
///
/// token must follow `(user|admin)-[user-id].[expriration].[signarute]`
pub fn create_token(user_id: Id) -> Result<String> {
	Ok(format!("user-{user_id}.expriration.signature"))
}

/// Parse Token
///
///
pub fn parse_token(token: &str) -> Result<(String, Id, String, String,)> {
	let (_token, role, user_id, exp, sign) = regex_captures!(r#"^(.+)-(\d+)\.(.+)\.(.+)"#, token)
		.ok_or(Error::AuthFailTokenWrongFormat)?;

	let user_id = user_id.parse::<Id>().map_err(|_| Error::AuthFailTokenWrongFormat)?;

	Ok((role.to_string(), user_id, exp.to_string(), sign.to_string()))
}