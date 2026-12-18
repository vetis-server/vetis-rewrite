//! Actions module defines two submodules, one for header and other for query
//! Both header and query can be similar in some aspected, but there might some
//! edge cases which makes necessary have them splited.
use serde::{Deserialize, Serialize};

/// Header action module
pub mod header_action;
/// Query action module
pub mod query_action;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
/// Any possible rewrite action in a header field or query param
pub enum RewriteAction {
    /// Set
    Set,
    /// Add
    Add,
    /// Delete
    Delete,
    /// Replace
    Replace,
}
