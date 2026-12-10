#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

/// Regex rewrite module
pub mod path_regex;
/// Query rewrite module
pub mod query;
/// Replace rewrite module
pub mod replace;
/// Replace req_headers module
pub mod req_headers;
/// Replace res_headers module
pub mod res_headers;
/// Strip prefix rewrite module
pub mod strip;
#[cfg(test)]
mod tests;
