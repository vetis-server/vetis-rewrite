use crate::action::{RewriteAction, header_action::HeaderAction};
use cel::Context;
use http::{HeaderName, HeaderValue};
use regex::Regex;
use serde::{Deserialize, Serialize};
use vetis::{
    Request, Response, ToCompactString as _, VetisFutureResult, VetisHook, VetisResult,
    errors::VetisError,
    hook::{Hook, HookPhase},
    matcher::{Matcher, MatcherConfig},
};

/// A builder for creating a `ReqHeadersHookConfig`.
pub struct HookConfigBuilder {
    matcher: Option<Box<dyn MatcherConfig>>,
    actions: Vec<HeaderAction>,
}

impl HookConfigBuilder {
    /// Allow set a matcher
    pub fn matcher<M>(mut self, matcher: M) -> Self
    where
        M: MatcherConfig + 'static,
    {
        self.matcher = Some(Box::new(matcher));
        self
    }

    /// Allow add action
    pub fn add_action(mut self, action: HeaderAction) -> Self {
        self.actions.push(action);
        self.actions
            .sort_by_key(|header_action| *header_action.action());
        self
    }

    /// Build the `HeaderRewriteHookConfig` with the configured settings.
    pub fn build(self) -> VetisResult<HeaderRewriteHookConfig> {
        Ok(HeaderRewriteHookConfig {
            matcher: self.matcher,
            actions: self.actions.into_boxed_slice(),
        })
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
/// A struct with request header rewrite configuration.
///
/// # Fields
///
/// * `matcher` - A optional matcher which can be used to trigger this hook.
/// * `actions` - A slice of query actions.
///
/// # Examples
///
/// ```rust,no_run
/// use vetis_rewrite::{action::{HeaderAction, RewriteAction}, header::HookConfig};
///
/// let header_action  = HeaderAction::builder()
///     .action(RewriteAction::Add)
///     .name("Content-Type")
///     .value("application/json")
///     .build();
///
/// let header_hook_config = HookConfig::builder()
///     .add_action(header_action)
///     .build();
/// ```
///
/// # Notes
///
/// For performance reasons, keep the number of request header rewrites low.
pub struct HeaderRewriteHookConfig {
    matcher: Option<Box<dyn MatcherConfig>>,
    actions: Box<[HeaderAction]>,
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
    pub fn builder() -> HookConfigBuilder {
        HookConfigBuilder {
            matcher: None,
            actions: Vec::new(),
        }
    }

    /// Returns actions
    pub fn actions(&self) -> &[HeaderAction] {
        &self.actions
    }

    /// Return mutable actions
    pub fn actions_mut(&mut self) -> &mut [HeaderAction] {
        &mut self.actions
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
    /// Build a new HeaderRewriteHook out of its configuration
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
        mut request: Request,
        response: Option<Response>,
    ) -> VetisFutureResult<'a, (Request, Option<Response>)> {
        let future = async move {
            for header_action in &self.config.actions {
                let header_name = HeaderName::from_bytes(header_action.name().as_bytes())
                    .map_err(|e| VetisError::hook(e.to_compact_string()))?;
                match header_action.action() {
                    RewriteAction::Set if let Some(header_value) = header_action.value() => {
                        let headers = request.headers_mut();
                        let header_value = HeaderValue::from_str(header_value)
                            .map_err(|e| VetisError::hook(e.to_compact_string()))?;
                        headers.insert(header_name, header_value);
                    }
                    RewriteAction::Add if let Some(header_value) = header_action.value() => {
                        let header_value = HeaderValue::from_str(header_value)
                            .map_err(|e| VetisError::hook(e.to_compact_string()))?;
                        request.headers_mut().append(header_name, header_value);
                    }
                    RewriteAction::Delete => {
                        request.headers_mut().remove(header_name);
                    }
                    RewriteAction::Replace if let Some(find_value) = header_action.value() => {
                        let headers = request.headers_mut();
                        let header_value = headers.get_mut(header_name);
                        if let Some(header_value) = header_value {
                            let regex = Regex::new(find_value)
                                .map_err(|e| VetisError::hook(e.to_compact_string()))?;
                            if regex.is_match(find_value)
                                && let Some(replacement) = header_action.replacement()
                            {
                                *header_value = HeaderValue::from_str(replacement)
                                    .map_err(|e| VetisError::hook(e.to_compact_string()))?;
                            }
                        }
                    }
                    _ => {}
                }
            }

            Ok((request, response))
        };

        Box::pin(future)
    }
}
