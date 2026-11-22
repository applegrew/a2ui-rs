mod schema_validator;
pub mod v10;

pub use schema_validator::{validate, SchemaValidator, ValidationError};
pub use v10::StableSchemaRegistry;
