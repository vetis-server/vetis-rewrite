use serde::{Deserialize, Serialize};
use vetis::{
    Str, ToCompactString, VetisResult,
    errors::{ConfigError, VetisError},
};

use crate::action::RewriteAction;

/// Allow builder a header action
///
/// # Fields
///
/// * `action` - What needs to be done in a header field, eg: Add or Replace
/// * `name` - Header field name
/// * `value` - Optional for some actions
/// * `replacement` - Optional and only used by replace action
pub struct HeaderActionBuilder<'a> {
    action: RewriteAction,
    name: &'a str,
    value: Option<&'a str>,
    replacement: Option<&'a str>,
}

impl<'a> HeaderActionBuilder<'a> {
    /// Allow set rewrite action
    pub fn action(mut self, action: RewriteAction) -> Self {
        self.action = action;
        self
    }

    /// Allow set header field name
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    /// Allow set header field value
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = Some(value);
        self
    }

    /// Allow set header field value replacement
    pub fn replacement(mut self, value: &'a str) -> Self {
        self.replacement = Some(value);
        self
    }

    /// Creates a new header action
    pub fn build(self) -> VetisResult<HeaderAction> {
        if self.name == "none" || self.name.is_empty() {
            return Err(VetisError::config(ConfigError::hook(
                "Please provide a valid header field name",
            )));
        }

        if matches!(
            self.action,
            RewriteAction::Set | RewriteAction::Add | RewriteAction::Replace
        ) && self.value.is_none()
        {
            return Err(VetisError::config(ConfigError::hook("Missing value")));
        }

        if self.action == RewriteAction::Replace && self.replacement.is_none() {
            return Err(VetisError::config(ConfigError::hook("Missing replacement")));
        }

        Ok(HeaderAction {
            action: self.action,
            name: self.name.to_compact_string(),
            value: self.value.map(|v| v.to_compact_string()),
            replacement: self.replacement.map(|r| r.to_compact_string()),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
/// Allow perform actions in a header field
///
/// A header action can be used by either header and res_header rewrite
/// hooks since both operates with request and response headers
pub struct HeaderAction {
    action: RewriteAction,
    name: Str,
    value: Option<Str>,
    replacement: Option<Str>,
}

impl HeaderAction {
    /// Returns a new builder for header action
    pub fn builder<'a>() -> HeaderActionBuilder<'a> {
        HeaderActionBuilder {
            action: RewriteAction::Add,
            name: "none",
            value: None,
            replacement: None,
        }
    }

    /// Returns a rewrite action
    pub fn action(&self) -> &RewriteAction {
        &self.action
    }

    /// Returns a header name
    pub fn name(&self) -> &Str {
        &self.name
    }

    /// Returns a header value
    pub fn value(&self) -> Option<&Str> {
        self.value.as_ref()
    }

    /// Returns a header replacement value
    pub fn replacement(&self) -> Option<&Str> {
        self.replacement.as_ref()
    }
}
