use cel::Context;
use compact_str::ToCompactString;
use http::Uri;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use vetis::{
    Request, Response, Str, VetisFutureResult, VetisHook, VetisResult,
    errors::{ConfigError, VetisError},
    hook::{Hook, HookPhase},
    matcher::{Matcher, MatcherConfig},
};

/// A builder for creating a `ReplaceHookConfig`.
pub struct HookConfigBuilder<'a> {
    matcher: Option<Box<dyn MatcherConfig>>,
    target: &'a str,
    replacement: &'a str,
    limit: Option<usize>,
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

    /// Allow set a target pattern
    ///
    /// # Arguments
    ///
    /// * `target` - Regex pattern to use
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn target(mut self, target: &'a str) -> Self {
        self.target = target;
        self
    }

    /// Allow set a replacement pattern
    ///
    /// # Arguments
    ///
    /// * `replacement` - Allow specify the replacement pattern with capture group placeholders
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn replacement(mut self, replacement: &'a str) -> Self {
        self.replacement = replacement;
        self
    }

    /// Allow set a limit
    ///
    /// # Returns
    ///
    /// * `Self` - The builder.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Build the `ReplaceRewriteHookConfig` with the configured settings.
    ///
    /// # Returns
    ///
    /// * `VetisResult<ReplaceRewriteHookConfig>` - The `ReplaceRewriteHookConfig` with the configured settings.
    pub fn build(self) -> VetisResult<ReplaceRewriteHookConfig> {
        if self.target.is_empty() {
            return Err(VetisError::config(ConfigError::hook(
                "Target cannot be empty!",
            )));
        }

        if self.replacement.is_empty() {
            return Err(VetisError::config(ConfigError::hook(
                "Replacement cannot be empty!",
            )));
        }

        if let Err(e) = Regex::new(self.target) {
            return Err(VetisError::Hook(e.to_compact_string()));
        }

        Ok(ReplaceRewriteHookConfig {
            matcher: self.matcher,
            target: self.target.to_compact_string(),
            replacement: self.replacement.to_compact_string(),
            limit: self.limit,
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
/// use vetis_rewrite::replace::HookConfig;
///
/// let auth = HookConfig::builder()
///     .target(r"/(hello*)/(world*)")
///     .replacement("/$2/$1")
///     .build();
/// ```
pub struct ReplaceRewriteHookConfig {
    matcher: Option<Box<dyn MatcherConfig>>,
    target: Str,
    replacement: Str,
    limit: Option<usize>,
}

#[typetag::serde(name = "replace_rewrite")]
impl vetis::hook::HookConfig for ReplaceRewriteHookConfig {
    fn matcher(&self) -> Option<&dyn MatcherConfig> {
        self.matcher.as_ref().map(|m| m.as_ref())
    }

    fn boxed_clone(&self) -> Box<dyn vetis::hook::HookConfig> {
        Box::new(self.clone())
    }

    fn boxed_hook(&self) -> Box<dyn VetisHook> {
        Box::new(ReplaceRewriteHook::new(self.clone()))
    }
}

impl ReplaceRewriteHookConfig {
    /// Creates a new `HookConfigBuilder` with default settings.
    ///
    /// # Returns
    ///
    /// * `HookConfigBuilder` - The builder.
    pub fn builder<'a>() -> HookConfigBuilder<'a> {
        HookConfigBuilder {
            matcher: None,
            target: "/service",
            replacement: "/api",
            limit: None,
        }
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

    /// Return replacement expression
    ///
    /// # Returns
    ///
    /// * `&String` - Rewrite mode.
    pub fn replacement(&self) -> &str {
        &self.replacement
    }

    /// Return mutable replacement expression
    ///
    /// # Returns
    ///
    /// * `&mut Str` - Rewrite mode.
    pub fn replacement_mut(&mut self) -> &mut Str {
        &mut self.replacement
    }

    /// Return replacement limit
    ///
    /// # Returns
    ///
    /// * `Option<usize>` - Rewrite mode.
    pub fn limit(&self) -> Option<usize> {
        self.limit
    }

    /// Return mutable replacement limit
    ///
    /// # Returns
    ///
    /// * `&mut Option<usize>` - Rewrite mode.
    pub fn limit_mut(&mut self) -> Option<&mut usize> {
        self.limit.as_mut()
    }
}

/// HookReplaceHook allow replace uri
pub struct ReplaceRewriteHook {
    matcher: Option<Box<dyn Matcher>>,
    target: Option<Regex>,
    config: ReplaceRewriteHookConfig,
}

unsafe impl Send for ReplaceRewriteHook {}
unsafe impl Sync for ReplaceRewriteHook {}

impl ReplaceRewriteHook {
    /// Build a new RegexHook out of its configuration
    pub fn new(config: ReplaceRewriteHookConfig) -> Self {
        Self {
            matcher: None,
            target: None,
            config,
        }
    }

    /// Return reference to the hook configuration
    pub fn config(&self) -> &ReplaceRewriteHookConfig {
        &self.config
    }

    /// Return mutable reference to the hook configuration
    pub fn config_mut(&mut self) -> &mut ReplaceRewriteHookConfig {
        &mut self.config
    }
}

impl Hook for ReplaceRewriteHook {
    fn init<'a>(&'a mut self) -> VetisFutureResult<'a, ()> {
        Box::pin(async move {
            let target = Regex::new(&self.config.target)
                .map_err(|e| VetisError::hook(e.to_compact_string()))?;
            let matcher = self
                .config
                .matcher
                .as_ref()
                .map(|matcher_config| matcher_config.boxed_matcher());
            self.target = Some(target);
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
        mut request: Request,
        response: Option<Response>,
    ) -> VetisFutureResult<'a, (Request, Option<Response>)> {
        let future = async move {
            let source_uri = request.uri_mut();

            let replacement_uri = &self.config.replacement;

            if let Some(target) = &self.target {
                let replaced_uri = target
                    .replacen(
                        &source_uri.to_string(),
                        self.config.limit.unwrap_or(1),
                        replacement_uri.to_string(),
                    )
                    .to_string();

                *source_uri = Uri::from_str(&replaced_uri)
                    .map_err(|e| VetisError::hook(e.to_compact_string()))?;
            }

            Ok((request, response))
        };

        Box::pin(future)
    }
}
