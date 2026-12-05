use super::api::{
	Avatar, AvatarReq, Login, LoginByTokenReq, LoginReq, LogoutReq, RenewReq,
	SaveAvatarReq, SaveReq, MAX_AVATAR_LEN,
};
use super::db::Users;
use super::{Session, Timeout, User};
use crate::api::{Error, Result};

use std::time::Duration;

use chuchi::header::RequestHeader;
use chuchi::Chuchi;

use chuchi::api;

use chuchi::api::response::ResponseSettings;
use core_lib::users::{get_token, get_token_from_cookie, DATA_TOKEN_COOKIE};

// 1/2 year
const TIMEOUT_DURATION: Duration = Duration::from_secs(365 * 24 * 60 * 60 * 60);

pub async fn sess_user_from_req(
	header: &RequestHeader,
	users: &Users,
) -> Result<(Session, User)> {
	let token = get_token(header).ok_or(Error::MissingAuthToken)?;

	users
		.by_sess_token(&token)
		.await?
		.ok_or(Error::InvalidAuthToken)
}

#[allow(dead_code)]
pub async fn sess_user_from_cookie(
	header: &RequestHeader,
	users: &Users,
) -> Result<(Session, User)> {
	let token = get_token_from_cookie(header).ok_or(Error::MissingDataToken)?;

	users
		.by_data_token(&token)
		.await?
		.ok_or(Error::InvalidDataToken)
}

fn set_cookie(headers: &mut ResponseSettings, sess: Option<&Session>) {
	let setts = if crate::Args::enable_cors() {
		"Path=/; HttpOnly; SameSite=None; Secure"
	} else {
		"Path=/; HttpOnly; SameSite=Strict; Secure"
	};

	if let Some(sess) = sess {
		headers.header(
			"set-cookie",
			format!("{DATA_TOKEN_COOKIE}={}; {setts}", sess.data_token),
		);
	} else {
		headers.header("set-cookie", format!("{DATA_TOKEN_COOKIE}=; {setts}"));
	}
}

#[api(LoginReq)]
async fn login(
	req: LoginReq,
	users: &Users,
	resp_header: &mut ResponseSettings,
) -> Result<Login> {
	let user = users
		.login(&req.username, &req.password)
		.await?
		.ok_or(Error::LoginIncorrect)?;

	// create Session
	let session = users.session_insert(user.id, Timeout::new(TIMEOUT_DURATION));

	set_cookie(resp_header, Some(&session));

	Ok(Login { user, session })
}

#[api(LoginByTokenReq)]
async fn login_by_token(
	header: &RequestHeader,
	users: &Users,
	resp_header: &mut ResponseSettings,
) -> Result<Login> {
	let (session, user) = sess_user_from_req(header, users).await?;

	set_cookie(resp_header, Some(&session));

	Ok(Login { user, session })
}

#[api(RenewReq)]
async fn renew(
	header: &RequestHeader,
	users: &Users,
	resp_header: &mut ResponseSettings,
) -> Result<Login> {
	let (session, user) = sess_user_from_req(header, users).await?;

	users.session_remove(&session.token);

	// create Session
	let session = users.session_insert(user.id, Timeout::new(TIMEOUT_DURATION));

	set_cookie(resp_header, Some(&session));

	Ok(Login { user, session })
}

#[api(LogoutReq)]
async fn logout(
	header: &RequestHeader,
	users: &Users,
	resp_header: &mut ResponseSettings,
) -> Result<()> {
	let (session, _) = sess_user_from_req(header, users).await?;

	users.session_remove(&session.token);

	// set cookies
	set_cookie(resp_header, None);

	Ok(())
}

#[api(SaveReq)]
async fn save(
	req: SaveReq,
	header: &RequestHeader,
	users: &Users,
) -> Result<User> {
	let (_, mut user) = sess_user_from_req(header, users).await?;

	user.name = req.name;
	users
		.update(&user.id, &user.name, req.password.as_deref())
		.await?;

	Ok(user)
}

#[api(AvatarReq)]
async fn get_avatar(header: &RequestHeader, users: &Users) -> Result<Avatar> {
	let (_, user) = sess_user_from_req(header, users).await?;

	Ok(Avatar {
		avatar: users.avatar(&user.id).await?,
	})
}

#[api(SaveAvatarReq)]
async fn save_avatar(
	req: SaveAvatarReq,
	header: &RequestHeader,
	users: &Users,
) -> Result<()> {
	let (_, user) = sess_user_from_req(header, users).await?;

	if let Some(avatar) = &req.avatar {
		let base64 = ["data:image/jpeg;base64,", "data:image/png;base64,"]
			.iter()
			.find_map(|p| avatar.strip_prefix(p));
		let valid = base64.is_some_and(|b| {
			b.bytes()
				.all(|c| c.is_ascii_alphanumeric() || b"+/=".contains(&c))
		});
		if !valid || avatar.len() > MAX_AVATAR_LEN {
			return Err(Error::Request("invalid avatar".into()));
		}
	}

	users.set_avatar(&user.id, req.avatar).await?;

	Ok(())
}

pub fn add_routes(server: &mut Chuchi) {
	server.add_route(login);
	server.add_route(login_by_token);
	server.add_route(renew);
	server.add_route(logout);
	server.add_route(save);
	server.add_route(get_avatar);
	server.add_route(save_avatar);
}
