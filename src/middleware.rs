use axum::{
    async_trait,
    extract::{FromRequest, Request},
    http::StatusCode,
    Json,
};
use serde::de::DeserializeOwned;
use validator::Validate;

use crate::error::{ApiError, AppError};

#[derive(Debug)]
pub struct ValidatedJson<T>(pub T);

#[async_trait]
impl<T, S> FromRequest<S> for ValidatedJson<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(req, state)
            .await
            .map_err(|rejection| {
                ApiError::new(
                    "INVALID_JSON",
                    &format!("Invalid JSON: {}", rejection),
                    StatusCode::BAD_REQUEST,
                )
            })?;

        value.validate().map_err(|validation_errors| {
            let error_messages: Vec<String> = validation_errors
                .field_errors()
                .iter()
                .flat_map(|(field, errors)| {
                    errors.iter().map(move |error| {
                        format!(
                            "{}: {}",
                            field,
                            error.message.as_ref().unwrap_or(&"Validation failed".into())
                        )
                    })
                })
                .collect();

            let app_error = AppError::Validation {
                message: error_messages.join(", "),
            };
            ApiError::from(app_error)
        })?;

        Ok(ValidatedJson(value))
    }
}
