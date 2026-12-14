use axum::{
    extract::{FromRequest, FromRequestParts, Json, Request, rejection::JsonRejection},
    http::{StatusCode, request::Parts},
};
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use validator::Validate;

#[derive(Clone)]
pub struct AppState {
    pub users: HashMap<String, String>,
}

pub struct CurrentUser(pub String);

impl FromRequestParts<AppState> for CurrentUser
where
    AppState: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get("x-api-key")
            .and_then(|value| value.to_str().ok())
            .ok_or((StatusCode::UNAUTHORIZED, "x-api-key header not found"))?;

        match state.users.get(header) {
            Some(user) => Ok(CurrentUser(user.clone())),
            None => Err((
                StatusCode::UNAUTHORIZED,
                "error, not possoble to find the user with this api key",
            )),
        }
    }
}

pub struct ValidatedJson<T>(pub T);

impl<S, T> FromRequest<S> for ValidatedJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
    Json<T>: FromRequest<S, Rejection = JsonRejection>,
{
    type Rejection = (StatusCode, String);

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(request, state)
            .await
            .map_err(|rejection| (rejection.status(), rejection.body_text()))?;
        value
            .validate()
            .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))?;
        Ok(ValidatedJson(value))
    }
}
