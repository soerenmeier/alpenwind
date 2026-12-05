mod checked_user;
mod data;
#[cfg(not(feature = "i-am-core"))]
mod db;
#[cfg(feature = "i-am-core")]
pub mod db;
mod sessions;
mod timeout;
mod users;

use std::error::Error as StdError;

pub use checked_user::{
	CheckedUser, DataToken, NormalToken, RightsAny, RightsRoot,
};
pub use data::{Rights, Session, Token, User};
pub use sessions::Sessions;
pub use timeout::Timeout;
pub use users::Users;

use std::fmt;

use chuchi::{
	error::{ClientErrorKind, ErrorKind, ServerErrorKind},
	extractor::ExtractorError,
	header::RequestHeader,
};

pub fn get_token(header: &RequestHeader) -> Option<Token> {
	header.value("auth-token").and_then(|t| t.parse().ok())
}

/// The `__Host-` prefix makes the browser refuse the cookie when it is set
/// with a `Domain` (or without `Secure` and `Path=/`), so a parent or sibling
/// domain can't plant its own data token.
pub const DATA_TOKEN_COOKIE: &str = "__Host-data-token";

pub fn get_token_from_cookie(header: &RequestHeader) -> Option<Token> {
	// the browser might send other cookies as well (for example from a
	// parent domain)
	header
		.value("cookie")?
		.split(';')
		.filter_map(|c| {
			c.trim().strip_prefix(DATA_TOKEN_COOKIE)?.strip_prefix('=')
		})
		.find_map(|t| t.trim().parse().ok())
}

#[derive(Debug)]
pub enum Error {
	MissingAuthToken,
	MissingDataToken,
	InvalidAuthToken,
	InvalidDataToken,
	InvalidUser,
	Db(chuchi_postgres::Error),
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		fmt::Debug::fmt(self, f)
	}
}

impl std::error::Error for Error {}

impl ExtractorError for Error {
	fn error_kind(&self) -> ErrorKind {
		match self {
			Self::MissingAuthToken | Self::MissingDataToken => {
				ClientErrorKind::BadRequest.into()
			}
			Self::InvalidAuthToken
			| Self::InvalidDataToken
			| Self::InvalidUser => ClientErrorKind::Forbidden.into(),
			Self::Db(_) => ServerErrorKind::InternalServerError.into(),
		}
	}

	fn into_std(self) -> Box<dyn StdError + Send + Sync> {
		Box::new(self)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	use chuchi::header::{HeaderValues, Method};

	fn header(cookie: &str) -> RequestHeader {
		let mut values = HeaderValues::new();
		values.insert("cookie", cookie);

		RequestHeader {
			address: ([127, 0, 0, 1], 0).into(),
			method: Method::GET,
			uri: "/".parse().unwrap(),
			values,
		}
	}

	#[test]
	fn token_from_cookie() {
		let token = Token::new();

		for cookie in [
			format!("{DATA_TOKEN_COOKIE}={token}"),
			format!("other=1; {DATA_TOKEN_COOKIE}={token}"),
			format!("{DATA_TOKEN_COOKIE}={token};other=1"),
			format!("{DATA_TOKEN_COOKIE}=; {DATA_TOKEN_COOKIE}={token}"),
		] {
			assert_eq!(
				get_token_from_cookie(&header(&cookie)),
				Some(token.clone())
			);
		}

		for cookie in [
			"other=1".to_string(),
			format!("data-token={token}"),
			format!("{DATA_TOKEN_COOKIE}x={token}"),
		] {
			assert_eq!(get_token_from_cookie(&header(&cookie)), None);
		}
	}
}
