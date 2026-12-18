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

/// A builder to help create `RewriteHookConfig`.
pub struct HookConfigBuilder<'a> {
    matcher: Option<Box<dyn MatcherConfig>>,
    target: &'a str,
    replacement: &'a str,
}

impl<'a> HookConfigBuilder<'a> {
    /// Allow set a matcher
    pub fn matcher<M>(mut self, matcher: M) -> Self
    where
        M: MatcherConfig + 'static,
    {
        self.matcher = Some(Box::new(matcher));
        self
    }

    /// Allow set a target pattern
    pub fn target(mut self, target: &'a str) -> Self {
        self.target = target;
        self
    }

    /// Allow set a replacement pattern
    pub fn replacement(mut self, replacement: &'a str) -> Self {
        self.replacement = replacement;
        self
    }

    /// Build the `PathRegexRewriteHookConfig` with the configured settings.
    pub fn build(self) -> VetisResult<PathRegexRewriteHookConfig> {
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

        Ok(PathRegexRewriteHookConfig {
            matcher: self.matcher,
            target: self.target.to_compact_string(),
            replacement: self.replacement.to_compact_string(),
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
pub struct PathRegexRewriteHookConfig {
    matcher: Option<Box<dyn MatcherConfig>>,
    target: Str,
    replacement: Str,
}

#[typetag::serde(name = "path_regex_rewrite")]
impl vetis::hook::HookConfig for PathRegexRewriteHookConfig {
    fn matcher(&self) -> Option<&dyn MatcherConfig> {
        self.matcher.as_ref().map(|m| m.as_ref())
    }

    fn boxed_clone(&self) -> Box<dyn vetis::hook::HookConfig> {
        Box::new(self.clone())
    }

    fn boxed_hook(&self) -> Box<dyn VetisHook> {
        Box::new(PathRegexRewriteHook::new(self.clone()))
    }
}

impl PathRegexRewriteHookConfig {
    /// Creates a new `HookConfigBuilder` with default settings.
    pub fn builder<'a>() -> HookConfigBuilder<'a> {
        HookConfigBuilder {
            matcher: None,
            target: "/api",
            replacement: "/api.php?action=$1",
        }
    }

    /// Return match pattern
    pub fn target(&self) -> &str {
        &self.target
    }

    /// Return mutable match pattern
    pub fn target_mut(&mut self) -> &mut Str {
        &mut self.target
    }

    /// Return replacement expression
    pub fn replacement(&self) -> &str {
        &self.replacement
    }

    /// Return mutable replacement expression
    pub fn replacement_mut(&mut self) -> &mut Str {
        &mut self.replacement
    }
}

/// PathRegexRewriteHook allow rewrite uri using regex
pub struct PathRegexRewriteHook {
    matcher: Option<Box<dyn Matcher>>,
    target: Option<Regex>,
    config: PathRegexRewriteHookConfig,
}

unsafe impl Send for PathRegexRewriteHook {}
unsafe impl Sync for PathRegexRewriteHook {}

impl PathRegexRewriteHook {
    /// Build a new RegexRewriteHook out of its configuration
    pub fn new(config: PathRegexRewriteHookConfig) -> Self {
        Self {
            matcher: None,
            target: None,
            config,
        }
    }

    /// Return reference to the hook configuration
    pub fn config(&self) -> &PathRegexRewriteHookConfig {
        &self.config
    }

    /// Return mutable reference to the hook configuration
    pub fn config_mut(&mut self) -> &mut PathRegexRewriteHookConfig {
        &mut self.config
    }
}

impl Hook for PathRegexRewriteHook {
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

            let target_uri = &self.config.replacement;

            if let Some(target) = &self.target {
                let replaced_uri = target
                    .replace_all(source_uri.path(), target_uri.to_string())
                    .to_string();

                *source_uri = Uri::from_str(&replaced_uri)
                    .map_err(|e| VetisError::hook(e.to_compact_string()))?;
            }
            Ok((request, response))
        };

        Box::pin(future)
    }
}
