use cel::Context;
use compact_str::ToCompactString;
use serde::{Deserialize, Serialize};
use vetis::{
    Request, Response, Str, VetisFutureResult, VetisHook, VetisResult,
    errors::{ConfigError, VetisError},
    hook::{Hook, HookPhase},
    matcher::{Matcher, MatcherConfig},
};

/// A builder for creating a `RewriteHookConfig`.
pub struct HookConfigBuilder<'a> {
    matcher: Option<Box<dyn MatcherConfig>>,
    param: &'a str,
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
        M: MatcherConfig + Send + Sync + 'static,
    {
        self.matcher = Some(Box::new(matcher));
        self
    }

    /// Allow set param name
    ///
    /// # Arguments
    ///
    /// * `param` - Query param name
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn param(mut self, param: &'a str) -> Self {
        self.param = param;
        self
    }

    /// Allow set query param value
    ///
    /// # Arguments
    ///
    /// * `param` - Query param name
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = value;
        self
    }

    /// Build the `QueryRewriteHookConfig` with the configured settings.
    ///
    /// # Returns
    ///
    /// * `VetisResult<QueryRewriteHookConfig>` - The `QueryRewriteHookConfig` with the configured settings.
    pub fn build(self) -> VetisResult<QueryRewriteHookConfig> {
        if self
            .param
            .is_empty()
        {
            return Err(VetisError::config(ConfigError::hook("Query param name cannot be empty!")));
        }

        if self
            .value
            .is_empty()
        {
            return Err(VetisError::config(ConfigError::hook(
                "Query param value cannot be empty!",
            )));
        }

        Ok(QueryRewriteHookConfig {
            matcher: self.matcher,
            param: self
                .param
                .to_compact_string(),
            value: self
                .value
                .to_compact_string(),
        })
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
/// A struct with regex rewrite configuration.
///
/// # Fields
///
/// * `target` - A regex pattern to match uri against to.
/// * `replacement` - The uri replacement.
///
/// # Examples
///
/// ```rust,no_run
/// use std::collections::HashMap;
/// use vetis_rewrite::{regex::HookConfig};
///
/// let auth = HookConfig::builder()
///     .target(r"/(hello*)/(world*)")
///     .replacement("/$2/$1")
///     .build();
/// ```
pub struct QueryRewriteHookConfig {
    matcher: Option<Box<dyn MatcherConfig>>,
    param: Str,
    value: Str,
}

#[typetag::serde(name = "query_rewrite")]
impl vetis::hook::HookConfig for QueryRewriteHookConfig {
    fn matcher(&self) -> Option<&dyn MatcherConfig> {
        self.matcher
            .as_ref()
            .map(|m| m.as_ref())
    }

    fn boxed_clone(&self) -> Box<dyn vetis::hook::HookConfig> {
        Box::new(self.clone())
    }

    fn boxed_hook(&self) -> Box<dyn VetisHook> {
        Box::new(QueryRewriteHook::new(self.clone()))
    }
}

impl QueryRewriteHookConfig {
    /// Creates a new `HookConfigBuilder` with default settings.
    ///
    /// # Returns
    ///
    /// * `HookConfigBuilder` - The builder.
    pub fn builder<'a>() -> HookConfigBuilder<'a> {
        HookConfigBuilder { matcher: None, param: "/api", value: "/api.php?action=$1" }
    }

    /// Return query param
    ///
    /// # Returns
    ///
    /// * `&str` - Rewrite mode.
    pub fn param(&self) -> &str {
        &self.param
    }

    /// Return mutable reference to the query param
    ///
    /// # Returns
    ///
    /// * `&Str` - Rewrite mode.
    pub fn param_mut(&mut self) -> &mut Str {
        &mut self.param
    }

    /// Return query param value
    ///
    /// # Returns
    ///
    /// * `&str` - Query param value.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Return mutable reference to the query param value
    ///
    /// # Returns
    ///
    /// * `&mut Str` - A mutable query param value.
    pub fn value_mut(&mut self) -> &mut Str {
        &mut self.value
    }
}

/// QueryRewriteHook allow rewrite uri using regex
pub struct QueryRewriteHook {
    matcher: Option<Box<dyn Matcher>>,
    config: QueryRewriteHookConfig,
}

unsafe impl Send for QueryRewriteHook {}
unsafe impl Sync for QueryRewriteHook {}

impl QueryRewriteHook {
    /// Build a new RegexHook out of its configuration
    pub fn new(config: QueryRewriteHookConfig) -> Self {
        Self { matcher: None, config }
    }

    /// Return reference to the hook configuration
    pub fn config(&self) -> &QueryRewriteHookConfig {
        &self.config
    }

    /// Return mutable reference to the hook configuration
    pub fn config_mut(&mut self) -> &mut QueryRewriteHookConfig {
        &mut self.config
    }
}

impl Hook for QueryRewriteHook {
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
        if let Some(matcher) = &self.matcher { matcher.is_match(context) } else { true }
    }

    fn phase(&self) -> HookPhase {
        HookPhase::Rewrite
    }

    fn matcher_mut(&mut self) -> Option<&mut Box<dyn Matcher>> {
        self.matcher
            .as_mut()
    }

    fn handle<'a>(
        &'a self,
        mut request: Request,
        response: Option<Response>,
    ) -> VetisFutureResult<'a, (Request, Option<Response>)> {
        let future = async move {
            let _source_uri = request.uri_mut();

            // TODO: Handle query params manipulation

            Ok((request, response))
        };

        Box::pin(future)
    }
}
