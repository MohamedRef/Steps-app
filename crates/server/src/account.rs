//! The account Durable Object's storage setup, outside `wasm` so its failure
//! path is tested natively.

use steps_protocol::cloud::{ApiError, ErrorCode};

use crate::sql::{Sql, SqlError};
use crate::{devices, hub};

/// Creates or upgrades every table the account keeps. Safe on every start.
pub fn migrate(db: &impl Sql) -> Result<(), SqlError> {
    devices::migrate(db)?;
    db.exec_batch(hub::SCHEMA)?;
    db.exec_batch(crate::login::ACCOUNT_SCHEMA)
}

/// Sets up storage, then sweeps the op log once. A failed sweep only costs
/// space, so it is logged through `warn` and the account still serves; a
/// failed migration is returned, and the object then refuses every request
/// with [`unavailable`] instead of half-working on a broken schema.
pub fn open(db: &impl Sql, warn: impl Fn(&str)) -> Result<(), String> {
    migrate(db).map_err(|e| e.to_string())?;
    if let Err(e) = hub::Hub::open(db).compact_once() {
        warn(&format!("op log sweep failed: {e}"));
    }
    Ok(())
}

/// Whether this object holds an account: the first sign-in made its tables.
/// Only a missing table says no; any other error says yes, so a storage
/// hiccup never makes a real account look unknown (and sign its devices out).
pub fn exists(db: &impl Sql) -> bool {
    match db.exec("SELECT 1 FROM devices LIMIT 1", &[]) {
        Ok(_) => true,
        Err(e) => !e.0.contains("no such table"),
    }
}

/// What an object with no account answers to anything but `/register`:
/// what a signed-out device gets, without creating any storage. Anyone can
/// name an account id in a refresh token, and each new id is a new object:
/// answering from an empty one keeps made-up ids from filling the free
/// plan's storage.
pub fn unknown(path: &str) -> ApiError {
    let (code, message) = match path {
        "/refresh" => (ErrorCode::Unauthorized, "unknown device or token"),
        _ => (ErrorCode::DeviceRevoked, "this device was signed out"),
    };
    ApiError { code, message: message.into(), retry_after_ms: None }
}

/// The answer to every request while the account's storage couldn't be set
/// up. The object retries on its next start.
pub fn unavailable(why: &str) -> ApiError {
    ApiError {
        code: ErrorCode::Internal,
        message: format!("this account's storage couldn't be set up ({why}); Steps Cloud retries on restart"),
        retry_after_ms: None,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::sql::testing::MemSql;

    #[test]
    fn a_fresh_account_opens() {
        let db = MemSql::new();
        let warned = RefCell::new(Vec::new());
        assert_eq!(open(&db, |w| warned.borrow_mut().push(w.to_owned())), Ok(()));
        assert!(warned.borrow().is_empty());
        assert_eq!(open(&db, |_| panic!("no warning on a restart")), Ok(()));
        assert_eq!(hub::Hub::open(&db).head_seq().unwrap(), 0);
    }

    #[test]
    fn a_made_up_account_leaves_no_storage() {
        let db = MemSql::new();
        assert!(!exists(&db));
        assert_eq!(unknown("/refresh").code, ErrorCode::Unauthorized);
        assert_eq!(unknown("/ws").code, ErrorCode::DeviceRevoked);
        let tables = db.exec("SELECT name FROM sqlite_master", &[]).unwrap();
        assert!(tables.is_empty(), "asking wrote nothing: {tables:?}");
        // The first sign-in makes the account; from then on it exists.
        open(&db, |_| {}).unwrap();
        assert!(exists(&db));
    }

    #[test]
    fn an_odd_error_still_counts_as_an_account() {
        // A `devices` that can't be read the usual way is still an account.
        let db = MemSql::new();
        db.exec_batch("CREATE VIEW devices AS SELECT 1 / 0 AS x WHERE abs(-9223372036854775808)").unwrap();
        assert!(db.exec("SELECT 1 FROM devices LIMIT 1", &[]).is_err());
        assert!(exists(&db));
    }

    #[test]
    fn a_failed_migration_is_reported_not_swallowed() {
        let db = MemSql::new();
        // A `meta` table of the wrong shape, so the schema steps can't be counted.
        db.exec_batch("CREATE TABLE meta (k TEXT)").unwrap();
        let why = open(&db, |_| {}).unwrap_err();
        let answer = unavailable(&why);
        assert_eq!(answer.code, ErrorCode::Internal);
        assert!(answer.message.contains(&why));
    }

    #[test]
    fn a_failed_sweep_only_warns() {
        let db = MemSql::new();
        // An op log that can't be written to: the schema is there, the sweep fails.
        db.exec_batch("CREATE VIEW ops AS SELECT 1 AS seq").unwrap();
        let warned = RefCell::new(Vec::new());
        assert_eq!(open(&db, |w| warned.borrow_mut().push(w.to_owned())), Ok(()));
        let warned = warned.into_inner();
        assert_eq!(warned.len(), 1);
        assert!(warned[0].starts_with("op log sweep failed: "), "{warned:?}");
    }
}
