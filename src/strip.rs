use cel::Context;
use compact_str::ToCompactString;
use http::{
    Uri,
    uri::{InvalidUri, Parts, PathAndQuery},
};
use serde::{Deserialize, Serialize};
use vetis::{
    Request, Response, Str, VetisFutureResult, VetisHook, VetisResult,
    errors::{ConfigError, VetisError},
    hook::{Hook, HookPhase},
    matcher::{Matcher, MatcherConfig},
};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
/// Strip mode to use
pub enum StripMode {
    /// Strip path prefix
    Prefix,
    /// Strip path suffix
    Suffix,
}

/// A builder for creating a `StripPrefixHookConfig`.
pub struct HookConfigBuilder<'a> {
    matcher: Option<Box<dyn MatcherConfig>>,
    target: &'a str,
    mode: StripMode,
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

    /// Allow set mode
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn mode(mut self, mode: StripMode) -> Self {
        self.mode = mode;
        self
    }

    /// Allow set target
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn target(mut self, target: &'a str) -> Self {
        self.target = target;
        self
    }

    /// Build the `StripRewriteHookConfig` with the configured settings.
    ///
    /// # Returns
    ///
    /// * `VetisResult<StripRewriteHookConfig>` - The `StripRewriteHookConfig` with the configured settings.
    pub fn build(self) -> VetisResult<StripRewriteHookConfig> {
        if self
            .target
            .is_empty()
        {
            return Err(VetisError::config(ConfigError::hook("Target cannot be empty!")));
        }

        Ok(StripRewriteHookConfig {
            matcher: self.matcher,
            mode: self.mode,
            target: self
                .target
                .to_compact_string(),
        })
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
/// A struct with regex rewrite configuration.
///
/// # Fields
///
/// * `pattern` - Target uri to regex to matchw with.
/// * `replacement` - The replacement uri.
///
/// # Examples
///
/// ```rust,no_run
/// use std::collections::HashMap;
/// use vetis_rewrite::strip_prefix::HookConfig;
///
/// let auth = HookConfig::builder()
///     .target("/home")
///     .build();
/// ```
pub struct StripRewriteHookConfig {
    matcher: Option<Box<dyn MatcherConfig>>,
    mode: StripMode,
    target: Str,
}

#[typetag::serde(name = "strip_rewrite")]
impl vetis::hook::HookConfig for StripRewriteHookConfig {
    fn matcher(&self) -> Option<&dyn MatcherConfig> {
        self.matcher
            .as_ref()
            .map(|m| m.as_ref())
    }

    fn boxed_clone(&self) -> Box<dyn vetis::hook::HookConfig> {
        Box::new(self.clone())
    }

    fn boxed_hook(&self) -> Box<dyn VetisHook> {
        Box::new(StripRewriteHook::new(self.clone()))
    }
}

impl StripRewriteHookConfig {
    /// Creates a new `HookConfigBuilder` with default settings.
    ///
    /// # Returns
    ///
    /// * `HookConfigBuilder` - The builder.
    pub fn builder<'a>() -> HookConfigBuilder<'a> {
        HookConfigBuilder { matcher: None, target: "/api", mode: StripMode::Prefix }
    }

    /// Return match pattern
    ///
    /// # Returns
    ///
    /// * `&String` - Rewrite mode.
    pub fn target(&self) -> &str {
        &self.target
    }

    /// Return mutable match pattern
    ///
    /// # Returns
    ///
    /// * `&mut Str` - Rewrite mode.
    pub fn target_mut(&mut self) -> &mut Str {
        &mut self.target
    }
}

/// HookReplaceHook allow replace uri
pub struct StripRewriteHook {
    matcher: Option<Box<dyn Matcher>>,
    config: StripRewriteHookConfig,
}

unsafe impl Send for StripRewriteHook {}
unsafe impl Sync for StripRewriteHook {}

impl StripRewriteHook {
    /// Build a new RegexHook out of its configuration
    pub fn new(config: StripRewriteHookConfig) -> Self {
        Self { matcher: None, config }
    }

    /// Return reference to the hook configuration
    pub fn config(&self) -> &StripRewriteHookConfig {
        &self.config
    }

    /// Return mutable reference to the hook configuration
    pub fn config_mut(&mut self) -> &mut StripRewriteHookConfig {
        &mut self.config
    }
}

impl Hook for StripRewriteHook {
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
            let uri_parts = request
                .uri()
                .clone()
                .into_parts();

            let Some(scheme) = uri_parts.scheme else {
                return Err(VetisError::hook("Missing uri scheme!"));
            };

            let Some(authority) = uri_parts.authority else {
                return Err(VetisError::hook("Missing uri authority!"));
            };

            let Some(path_and_query) = uri_parts.path_and_query else {
                return Err(VetisError::hook("Missing path and query!"));
            };

            // If the path doesnt start or end with target, return path as is
            let replaced_path = if self.config.mode == StripMode::Prefix {
                path_and_query
                    .path()
                    .strip_prefix(
                        &self
                            .config
                            .target
                            .to_string(),
                    )
            } else {
                path_and_query
                    .path()
                    .strip_suffix(
                        &self
                            .config
                            .target
                            .to_string(),
                    )
            }
            .unwrap_or(path_and_query.path());

            let new_path_and_query: std::result::Result<PathAndQuery, InvalidUri> =
                if let Some(query) = path_and_query.query() {
                    format!("{}?{}", replaced_path, query).parse()
                } else {
                    replaced_path.parse()
                };

            let Ok(new_path_and_query) = new_path_and_query else {
                return Err(VetisError::hook("Could not parse uri!"));
            };

            let mut parts = Parts::default();
            parts.scheme = Some(scheme);
            parts.authority = Some(authority);
            parts.path_and_query = Some(new_path_and_query);

            *request.uri_mut() =
                Uri::from_parts(parts).map_err(|e| VetisError::hook(e.to_compact_string()))?;

            Ok((request, response))
        };

        Box::pin(future)
    }
}
