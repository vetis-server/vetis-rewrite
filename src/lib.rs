#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

/// Action module
pub mod action;
/// Header rewrite module
pub mod header;
/// Path regex rewrite module
pub mod path_regex;
/// Query rewrite module
pub mod query;
/// Replace rewrite module
pub mod replace;
/// Response header rewrite module
pub mod res_header;
/// Strip path rewrite module
pub mod strip;
#[cfg(test)]
mod tests;
