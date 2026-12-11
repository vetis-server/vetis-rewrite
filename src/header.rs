use cel::Context;
use compact_str::ToCompactString;
use serde::{Deserialize, Serialize};
use vetis::{
    Request, Response, Str, VetisFutureResult, VetisHook, VetisResult,
    hook::{Hook, HookPhase},
    matcher::{Matcher, MatcherConfig},
};

/// A builder for creating a `ReqHeadersHookConfig`.
pub struct HookConfigBuilder<'a> {
    matcher: Option<Box<dyn MatcherConfig>>,
    field: &'a str,
    value: &'a str,
}

impl<'a> HookConfigBuilder<'a> {
    /// Allow set a matcher
    ///
    /// # Arguments
    ///
    /// * `matcher` - Matcher configuration to use
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn matcher<M>(mut self, matcher: M) -> Self
    where
        M: MatcherConfig + 'static,
    {
        self.matcher = Some(Box::new(matcher));
        self
    }

    /// Allow set a field
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn field(mut self, field: &'a str) -> Self {
        self.field = field;
        self
    }

    /// Allow set a value
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = value;
        self
    }

    /// Build the `HeaderRewriteHookConfig` with the configured settings.
    ///
    /// # Returns
    ///
    /// * `VetisResult<HeaderRewriteHookConfig>` - The `HeaderRewriteHookConfig` with the configured settings.
    pub fn build(self) -> VetisResult<HeaderRewriteHookConfig> {
        Ok(HeaderRewriteHookConfig {
            matcher: self.matcher,
            field: self.field.to_compact_string(),
            value: self.value.to_compact_string(),
        })
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
/// A struct with request header rewrite configuration.
///
/// # Fields
///
/// * `matcher` - Matcher which holds a condition to call this hook.
/// * `field` - Header field name.
/// * `value` - Header field value.
///
/// # Examples
///
/// ```rust,no_run
/// use std::collections::HashMap;
/// use vetis_rewrite::{RewriteMode, RequestHeaderRewriteHookConfig};
///
/// let auth = RequestHeaderRewriteHookConfig::builder()
///     .mode(RewriteModel::Regex)
///     .build();
/// ```
pub struct HeaderRewriteHookConfig {
    matcher: Option<Box<dyn MatcherConfig>>,
    field: Str,
    value: Str,
}

#[typetag::serde(name = "header_rewrite")]
impl vetis::hook::HookConfig for HeaderRewriteHookConfig {
    fn matcher(&self) -> Option<&dyn MatcherConfig> {
        self.matcher.as_ref().map(|m| m.as_ref())
    }

    fn boxed_clone(&self) -> Box<dyn vetis::hook::HookConfig> {
        Box::new(self.clone())
    }

    fn boxed_hook(&self) -> Box<dyn VetisHook> {
        Box::new(HeaderRewriteHook::new(self.clone()))
    }
}

impl HeaderRewriteHookConfig {
    /// Creates a new `HookConfigBuilder` with default settings.
    ///
    /// # Returns
    ///
    /// * `HookConfigBuilder` - The builder.
    pub fn builder<'a>() -> HookConfigBuilder<'a> {
        HookConfigBuilder {
            matcher: None,
            field: "/api/([a-z]*)",
            value: "/api.php?action=$1",
        }
    }

    /// Return field name
    ///
    /// # Returns
    ///
    /// * `&Str` - Field name.
    pub fn field(&self) -> &str {
        &self.field
    }

    /// Return mutable field name
    ///
    /// # Returns
    ///
    /// * `&mut Str` - Field name.
    pub fn field_mut(&mut self) -> &mut Str {
        &mut self.field
    }

    /// Return value expression
    ///
    /// # Returns
    ///
    /// * `&String` - Rewrite mode.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Return mutable value expression
    ///
    /// # Returns
    ///
    /// * `&mut Str` - Rewrite mode.
    pub fn value_mut(&mut self) -> &mut Str {
        &mut self.value
    }
}

/// ReqHeaderHook allow rewrite uri using regex
pub struct HeaderRewriteHook {
    matcher: Option<Box<dyn Matcher>>,
    #[allow(dead_code)]
    config: HeaderRewriteHookConfig,
}

unsafe impl Send for HeaderRewriteHook {}
unsafe impl Sync for HeaderRewriteHook {}

impl HeaderRewriteHook {
    /// Build a new RegexHook out of its configuration
    pub fn new(config: HeaderRewriteHookConfig) -> Self {
        Self {
            matcher: None,
            config,
        }
    }

    /// Return reference to the hook configuration
    pub fn config(&self) -> &HeaderRewriteHookConfig {
        &self.config
    }

    /// Return mutable reference to the hook configuration
    pub fn config_mut(&mut self) -> &mut HeaderRewriteHookConfig {
        &mut self.config
    }
}

impl Hook for HeaderRewriteHook {
    fn init<'a>(&'a mut self) -> VetisFutureResult<'a, ()> {
        Box::pin(async move {
            let matcher = self
                .config
                .matcher
                .as_ref()
                .map(|matcher_config| matcher_config.boxed_matcher());
            self.matcher = matcher;
            Ok(())
        })
    }

    fn has_matches(&self, context: &Context) -> bool {
        if let Some(matcher) = &self.matcher {
            matcher.is_match(context)
        } else {
            true
        }
    }

    fn phase(&self) -> HookPhase {
        HookPhase::Rewrite
    }

    fn matcher_mut(&mut self) -> Option<&mut Box<dyn Matcher>> {
        self.matcher.as_mut()
    }

    fn handle<'a>(
        &'a self,
        request: Request,
        response: Option<Response>,
    ) -> VetisFutureResult<'a, (Request, Option<Response>)> {
        let future = async move {
            let _source_uri = request.uri().clone();

            Ok((request, response))
        };

        Box::pin(future)
    }
}
