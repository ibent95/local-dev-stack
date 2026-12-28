//! `DATABASE_URL` settings: validate an optional connection URL.
//!
//! The template ships no database driver, so this module only checks and
//! exposes the URL; add the driver and connect from `bootstrap/database.rs`.

use std::io;

use super::{invalid, setting, url_scheme};

/// Schemes the templates' backing databases use on `lds-network`.
const SCHEMES: [&str; 5] = ["postgres", "postgresql", "mysql", "mariadb", "mongodb"];

/// Return the configured URL, or `None` when `DATABASE_URL` is unset.
pub fn url() -> io::Result<Option<String>> {
    let Some(value) = setting("DATABASE_URL")? else {
        return Ok(None);
    };
    let scheme = url_scheme(&value)?;
    if !SCHEMES.contains(&scheme) {
        return Err(invalid(
            "DATABASE_URL must use postgres, postgresql, mysql, mariadb, or mongodb",
        ));
    }
    Ok(Some(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_schemes_are_checked() {
        assert_eq!(url_scheme("postgres://db/app").unwrap(), "postgres");
        assert!(url_scheme("not-a-url").is_err());
        assert!(SCHEMES.contains(&"mongodb"));
    }
}
