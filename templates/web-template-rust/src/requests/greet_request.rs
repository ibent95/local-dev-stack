use serde::Deserialize;

use crate::error::AppError;

/// Only `name` is accepted from the greeting form.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GreetRequest {
    name: String,
}

impl GreetRequest {
    pub fn validated_name(&self) -> Result<&str, AppError> {
        validate_name(&self.name)
    }
}

/// The redirect may omit `name`; an empty query is the default landing page.
#[derive(Deserialize)]
pub struct GreetQuery {
    name: Option<String>,
}

impl GreetQuery {
    pub fn validated_name(&self) -> Result<Option<&str>, AppError> {
        match self.name.as_deref() {
            None => Ok(None),
            Some(name) if name.trim().is_empty() => Ok(None),
            Some(name) => validate_name(name).map(Some),
        }
    }
}

fn validate_name(value: &str) -> Result<&str, AppError> {
    let name = value.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("Please enter a name.".to_owned()));
    }
    if name.chars().count() > 60 {
        return Err(AppError::BadRequest(
            "Please use 60 characters or fewer.".to_owned(),
        ));
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::GreetRequest;

    #[test]
    fn validates_and_normalizes_the_name() {
        let request = GreetRequest {
            name: "  Ada  ".to_owned(),
        };
        assert_eq!(request.validated_name().unwrap(), "Ada");
        assert!(GreetRequest {
            name: "  ".to_owned()
        }
        .validated_name()
        .is_err());
        assert!(GreetRequest {
            name: "é".repeat(60)
        }
        .validated_name()
        .is_ok());
        assert!(GreetRequest {
            name: "é".repeat(61)
        }
        .validated_name()
        .is_err());
    }
}
