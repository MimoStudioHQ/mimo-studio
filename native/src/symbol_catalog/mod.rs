//! Compatibility shim — the symbol catalog lives in the `mimo-studio-catalog`
//! workspace crate. This module re-exports the public surface so existing
//! native callers keep compiling unchanged.
//!
//! New code should import directly from `mimo_studio_catalog::`. This shim
//! will eventually go away once every caller is migrated; for now it's
//! the lowest-risk move.
//!
//! See `docs/MCP_CLIENT.md` for why the shared MCP catalog surface lives in
//! its own crate.

pub use mimo_studio_catalog::convert_symbol;
// Re-exported for tests and future callers; not all are used inside `native`.
#[allow(unused_imports)]
pub use mimo_studio_catalog::{CatalogError, LibInfo, ResolvedSymbol, SymbolRef};
