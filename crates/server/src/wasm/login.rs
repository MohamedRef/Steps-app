//! One username's Durable Object (`crate::login`): who owns it, and the
//! wrong-password count.

use worker::{DurableObject, Env, Method, Request, Response, Result, State, durable_object};

use super::{api_error, now_ms};
use crate::internal::{LoginCheck, LoginClear, LoginSet};
use crate::login::{Checked, Login as Store, parse_key};
use steps_protocol::cloud::ErrorCode;
use study_sql::durable::DoSql;

#[durable_object]
pub struct Login {
    state: State,
}

fn sql_err(e: crate::sql::SqlError) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

impl DurableObject for Login {
    fn new(state: State, _env: Env) -> Self {
        Self { state }
    }

    async fn fetch(&self, mut req: Request) -> Result<Response> {
        let db = DoSql(self.state.storage().sql());
        let now = now_ms();
        match (req.method(), req.path().as_str()) {
            // A name nobody was ever given leaves no storage behind.
            (Method::Post, "/check") => {
                let body: LoginCheck = req.json().await?;
                let Some(key) = parse_key(&body.key) else {
                    return api_error(ErrorCode::InvalidRequest, "password_key must be 32 bytes, base64url");
                };
                let checked = match Store::existing(&db) {
                    Some(login) => login.check(&key, now).map_err(sql_err)?,
                    None => Checked::Wrong,
                };
                Response::from_json(&checked)
            }
            (Method::Post, "/set") => {
                let b: LoginSet = req.json().await?;
                let login = Store::new(&db).map_err(sql_err)?;
                if login.set(&b.account_id, &b.email, &b.salt, &b.verifier, now).map_err(sql_err)? {
                    Response::empty()
                } else {
                    api_error(ErrorCode::UsernameTaken, "another account uses this username")
                }
            }
            (Method::Post, "/clear") => {
                let b: LoginClear = req.json().await?;
                if let Some(login) = Store::existing(&db) {
                    login.clear(&b.account_id).map_err(sql_err)?;
                }
                Response::empty()
            }
            _ => api_error(ErrorCode::NotFound, "not found"),
        }
    }
}
