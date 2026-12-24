//! ANUI core: every operation the CLI and the MCP server offer is a function here.

pub mod contract;
pub mod project;
pub mod schema;
pub mod tokens;
pub mod verify;

pub use contract::{Diagnostic, Envelope, Error, Result, Status};
