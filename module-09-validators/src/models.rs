use crate::error::ApiError;
use axum::{
    extract::{
        Form, FromRequest, FromRequestParts, Query, Request,
        rejection::{FormRejection, JsonRejection},
    },
    http::request::Parts,
    response::Json,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::borrow::Cow;
use validator::{Validate, ValidationError};

// START OF LESSON 1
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

#[derive(Debug, Deserialize, Validate)]
pub struct SearchQuery {
    #[validate(length(min = 3, max = 50, message = "q must be 3-50 characters"))]
    pub q: String,
    #[validate(range(min = 1, message = "page start at index 1"))]
    pub page: Option<u32>,
    #[validate(range(min = 1, max = 100, message = "amount of elements min 1 max 100"))]
    pub per_page: Option<u32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct Contact {
    #[validate(length(min = 2, message = "name must have at least 2 characters"))]
    pub name: String,
    #[validate(email(message = "email not valid"))]
    pub email: String,
    #[validate(length(
        min = 10,
        max = 500,
        message = "message must have between 10 and 500 characters"
    ))]
    pub message: String,
}
// END OF LESSON 1

// START OF LESSON 2
pub struct ValidatedJson<T>(pub T);

impl<T, S> FromRequest<S> for ValidatedJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
    Json<T>: FromRequest<S, Rejection = JsonRejection>,
{
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(request, state).await?;
        value.validate()?;
        Ok(ValidatedJson(value))
    }
}

pub struct ValidatedQuery<T>(pub T);

impl<S, T> FromRequestParts<S> for ValidatedQuery<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Query(value) = Query::<T>::from_request_parts(parts, state).await?;
        value.validate()?;
        Ok(ValidatedQuery(value))
    }
}

pub struct ValidatedForm<T>(pub T);
impl<S, T> FromRequest<S> for ValidatedForm<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
    Form<T>: FromRequest<S, Rejection = FormRejection>,
{
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Form(value) = Form::<T>::from_request(request, state).await?;
        value.validate()?;
        Ok(ValidatedForm(value))
    }
}
// END OF LESSON 2

// START OF LESSON 3 - GARDE
#[derive(Debug, Deserialize, garde::Validate)]
pub struct GardeSignup {
    #[garde(length(min = 3, max = 20))]
    pub username: String,
    #[garde(email)]
    pub email: String,
    #[garde(range(min = 18, max = 120))]
    pub age: u8,
    #[garde(dive)] // Same as nested in validate
    pub address: GardeAddress,
    #[garde(skip)]
    pub newsletter: bool,
}

#[derive(Debug, Deserialize, garde::Validate)]
pub struct GardeAddress {
    #[garde(length(min = 2, max = 60))]
    pub city: String,
    #[garde(length(min = 6, max = 6))]
    pub zip: String,
}
// END OF LESSON 3
