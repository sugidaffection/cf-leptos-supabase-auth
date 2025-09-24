//! Validation utilities for form data
use validator::Validate;

/// Validation result type
pub type ValidationResult<T> = Result<T, ValidationErrors>;

/// Validation errors wrapper
#[derive(Debug)]
pub struct ValidationErrors {
    pub errors: Vec<String>,
}

impl ValidationErrors {
    pub fn new(errors: Vec<String>) -> Self {
        Self { errors }
    }
    
    pub fn from_validator_errors(errors: validator::ValidationErrors) -> Self {
        let error_messages: Vec<String> = errors
            .field_errors()
            .iter()
            .flat_map(|(_, field_errors)| {
                field_errors.iter().map(|e| {
                    e.message.clone().unwrap_or_else(|| "Validation error".to_string())
                })
            })
            .collect();
        
        Self::new(error_messages)
    }
}

/// Trait for validating form data
pub trait FormValidatable {
    type Output;
    
    /// Validate the form data
    fn validate(&self) -> ValidationResult<Self::Output>;
}

impl<T> FormValidatable for T
where
    T: Validate + Clone,
{
    type Output = T;
    
    fn validate(&self) -> ValidationResult<Self::Output> {
        match self.validate() {
            Ok(_) => Ok(self.clone()),
            Err(e) => Err(ValidationErrors::from_validator_errors(e)),
        }
    }
}

/// Extension trait for Result to easily convert validation errors
pub trait ValidationResultExt<T> {
    fn validate_form(self) -> Result<T, String>;
}

impl<T> ValidationResultExt<T> for Result<T, ValidationErrors> {
    fn validate_form(self) -> Result<T, String> {
        match self {
            Ok(value) => Ok(value),
            Err(errors) => {
                if errors.errors.is_empty() {
                    Err("Validation failed".to_string())
                } else {
                    Err(errors.errors.join(", "))
                }
            }
        }
    }
}