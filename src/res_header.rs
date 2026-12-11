use cel::Context;
use compact_str::ToCompactString;
use serde::{Deserialize, Serialize};
use vetis::{
    Request, Response, Str, VetisFutureResult, VetisHook, VetisResult,
    hook::{Hook, HookPhase},
    matcher::{Matcher, MatcherConfig},
};

/// A builder for creating a `ResHeadersHookConfig`.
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

    /// Build the `ResponseHeaderRewriteHookConfig` with the configured settings.
    ///
    /// # Returns
    ///
    /// * `VetisResult<ResponseHeaderRewriteHookConfig>` - The `ResponseHeaderRewriteHookConfig` with the configured settings.
    pub fn build(self) -> VetisResult<ResponseHeaderRewriteHookConfig> {
        Ok(ResponseHeaderRewriteHookConfig {
            matcher: self.matcher,
            field: self.field.to_compact_string(),
            value: self.value.to_compact_string(),
        })
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
/// A struct with response header rewrite configuration.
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
/// use vetis_rewrite::ResponseHeaderRewriteHookConfig;
///
/// let rewrite_hook__config = ResponseHeaderRewriteHookConfig::builder()
///     .build();
/// ```
pub struct ResponseHeaderRewriteHookConfig {
    matcher: Option<Box<dyn MatcherConfig>>,
    field: Str,
    value: Str,
}

#[typetag::serde(name = "res_header_rewrite")]
impl vetis::hook::HookConfig for ResponseHeaderRewriteHookConfig {
    fn matcher(&self) -> Option<&dyn MatcherConfig> {
        self.matcher.as_ref().map(|m| m.as_ref())
    }

    fn boxed_clone(&self) -> Box<dyn vetis::hook::HookConfig> {
        Box::new(self.clone())
    }

    fn boxed_hook(&self) -> Box<dyn VetisHook> {
        Box::new(ResponseHeaderRewriteHook::new(self.clone()))
    }
}

impl ResponseHeaderRewriteHookConfig {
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

    /// Return header field
    ///
    /// # Returns
    ///
    /// * `&Str` - Rewrite mode.
    pub fn field(&self) -> &Str {
        &self.field
    }

    /// Return mutable header field
    ///
    /// # Returns
    ///
    /// * `&mut Str` - Rewrite mode.
    pub fn field_mut(&mut self) -> &mut Str {
        &mut self.field
    }

    /// Return value
    ///
    /// # Returns
    ///
    /// * `&Str` - header value.
    pub fn value(&self) -> &Str {
        &self.value
    }

    /// Return mutable header value
    ///
    /// # Returns
    ///
    /// * `&mut Str` - Rewrite mode.
    pub fn value_mut(&mut self) -> &mut Str {
        &mut self.value
    }
}

/// ResponseHeaderRewriteHook allow manipulate response headers
pub struct ResponseHeaderRewriteHook {
    matcher: Option<Box<dyn Matcher>>,
    #[allow(dead_code)]
    config: ResponseHeaderRewriteHookConfig,
}

unsafe impl Send for ResponseHeaderRewriteHook {}
unsafe impl Sync for ResponseHeaderRewriteHook {}

impl ResponseHeaderRewriteHook {
    /// Build a new RegexHook out of its configuration
    pub fn new(config: ResponseHeaderRewriteHookConfig) -> Self {
        Self {
            matcher: None,
            config,
        }
    }

    /// Return reference to the hook configuration
    pub fn config(&self) -> &ResponseHeaderRewriteHookConfig {
        &self.config
    }

    /// Return mutable reference to the hook configuration
    pub fn config_mut(&mut self) -> &mut ResponseHeaderRewriteHookConfig {
        &mut self.config
    }
}

impl Hook for ResponseHeaderRewriteHook {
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
        HookPhase::PostContent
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
