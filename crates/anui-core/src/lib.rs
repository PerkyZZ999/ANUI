//! ANUI core: every operation the CLI and the MCP server offer is a function here.

pub mod compose;
pub mod contract;
pub mod discover;
pub mod install;
pub mod project;
pub mod registry;
pub mod review;
pub mod schema;
pub mod tokens;
pub mod validate;
pub mod verify;

pub use contract::{Diagnostic, Envelope, Error, Result, Status};
