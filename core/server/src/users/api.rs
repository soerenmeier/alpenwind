use super::{Session, User};
use crate::api::Error;

use serde::{Deserialize, Serialize};

use chuchi::api::{Method, Request};

// Login

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginReq {
	pub username: String,
	pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Login {
	pub user: User,
	pub session: Session,
}

impl Request for LoginReq {
	type Response = Login;
	type Error = Error;

	const PATH: &'static str = "/api/users/login";
	const METHOD: Method = Method::POST;
}

// Login by token

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginByTokenReq;

impl Request for LoginByTokenReq {
	type Response = Login;
	type Error = Error;

	const PATH: &'static str = "/api/users/loginbytoken";
	const METHOD: Method = Method::POST;
	const HEADERS: &'static [&'static str] = &["auth-token"];
}

// Renew session

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenewReq;

impl Request for RenewReq {
	type Response = Login;
	type Error = Error;

	const PATH: &'static str = "/api/users/renew";
	const METHOD: Method = Method::POST;
	const HEADERS: &'static [&'static str] = &["auth-token"];
}

// Logout

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogoutReq;

impl Request for LogoutReq {
	type Response = ();
	type Error = Error;

	const PATH: &'static str = "/api/users/logout";
	const METHOD: Method = Method::POST;
	const HEADERS: &'static [&'static str] = &["auth-token"];
}

// Save admin

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveReq {
	pub name: String,
	pub password: Option<String>,
}

impl Request for SaveReq {
	type Response = User;
	type Error = Error;

	const PATH: &'static str = "/api/users/save";
	const METHOD: Method = Method::POST;
	const HEADERS: &'static [&'static str] = &["auth-token"];
}

// Avatar

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvatarReq {}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Avatar {
	/// a data url (`data:image/jpeg;base64,...`)
	pub avatar: Option<String>,
}

impl Request for AvatarReq {
	type Response = Avatar;
	type Error = Error;

	const PATH: &'static str = "/api/users/avatar";
	const METHOD: Method = Method::GET;
	const HEADERS: &'static [&'static str] = &["auth-token"];
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveAvatarReq {
	/// a data url (`data:image/jpeg;base64,...`), `None` removes the avatar
	pub avatar: Option<String>,
}

/// the ui scales the image down to 256x256, this leaves plenty of room
pub const MAX_AVATAR_LEN: usize = 512 * 1024;

impl Request for SaveAvatarReq {
	type Response = ();
	type Error = Error;

	const PATH: &'static str = "/api/users/avatar";
	const METHOD: Method = Method::POST;
	const HEADERS: &'static [&'static str] = &["auth-token"];
	// the data url plus the json around it
	const SIZE_LIMIT: usize = MAX_AVATAR_LEN + 1024;
}
