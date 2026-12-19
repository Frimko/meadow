#![expect(
    clippy::module_inception,
    reason = "types/types.rs defines aliases behind the types module API"
)]

pub type AppError = Box<dyn std::error::Error>;
pub type Result<T> = std::result::Result<T, AppError>;
