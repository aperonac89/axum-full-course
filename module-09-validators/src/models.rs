use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use validator::{Validate, ValidationError};

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct Address {
    #[validate(length(min = 2, max = 60, message = "city must be 2-60 characters"))]
    pub city: String,
    #[validate(length(equal = 6, message = "zip must have 6 characters"))]
    pub zip: String,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct Signup {
    #[validate(length(min = 3, max = 20, message = "username must be 3-20 characters"))]
    pub username: String,
    #[validate(email(message = "emails is not valid"))]
    pub email: String,
    #[validate(range(
        min = 18,
        max = 120,
        message = "age must be between 18 and 120 years old"
    ))]
    pub age: u8,
    #[validate(custom(function = "strong_password"))]
    pub password: String,
    #[validate(nested)]
    pub address: Address,
}

pub fn strong_password(password: &str) -> Result<(), ValidationError> {
    if password.len() >= 8 && password.chars().any(|c| c.is_ascii_digit()) {
        Ok(())
    } else {
        let mut error = ValidationError::new("weak_password");
        error.message = Some(Cow::Borrowed(
            "password needs 8+ characters and at least a digit",
        ));
        Err(error)
    }
}
