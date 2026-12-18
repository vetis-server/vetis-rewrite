use std::{borrow::Cow, collections::HashMap};

use crate::action::{RewriteAction, query_action::QueryAction};
use cel::Context;
use http::{Uri, uri::PathAndQuery};
use regex::Regex;
use serde::{Deserialize, Serialize};
use vetis::{
    Request, Response, ToCompactString as _, VetisFutureResult, VetisHook, VetisResult,
    errors::{ConfigError, VetisError},
    hook::{Hook, HookPhase},
    matcher::{Matcher, MatcherConfig},
};

/// A builder for creating a `RewriteHookConfig`.
pub struct HookConfigBuilder {
    matcher: Option<Box<dyn MatcherConfig>>,
    actions: Vec<QueryAction>,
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
    pub fn add_action(mut self, action: QueryAction) -> Self {
        self.actions.push(action);
        self.actions
            .sort_by_key(|query_action| *query_action.action());
        self
    }

    /// Build the `QueryRewriteHookConfig` with the configured settings.
    pub fn build(self) -> VetisResult<QueryRewriteHookConfig> {
        if self.actions.is_empty() {
            return Err(VetisError::config(ConfigError::hook(
                "You must add query actions!",
            )));
        }

        Ok(QueryRewriteHookConfig {
            matcher: self.matcher,
            actions: self.actions.into_boxed_slice(),
        })
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
/// A struct with query rewrite configuration.
///
/// # Fields
///
/// * `matcher` - A optional matcher which can be used to trigger this hook.
/// * `actions` - A slice of query actions.
///
/// # Examples
///
/// ```rust,no_run
/// use vetis_rewrite::{action::{QueryAction, RewriteAction}, query::HookConfig};
///
/// let query_action  = QueryAction::builder()
///     .action(RewriteAction::Add)
///     .name("q")
///     .value("earth images")
///     .build();
///
/// let query_hook_config = HookConfig::builder()
///     .add_action(query_action)
///     .build();
/// ```
///
/// # Notes
///
/// For performance reasons, keep the number of query param rewrites low.
pub struct QueryRewriteHookConfig {
    matcher: Option<Box<dyn MatcherConfig>>,
    actions: Box<[QueryAction]>,
}

#[typetag::serde(name = "query_rewrite")]
impl vetis::hook::HookConfig for QueryRewriteHookConfig {
    fn matcher(&self) -> Option<&dyn MatcherConfig> {
        self.matcher.as_ref().map(|m| m.as_ref())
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
    pub fn builder() -> HookConfigBuilder {
        HookConfigBuilder {
            matcher: None,
            actions: Vec::new(),
        }
    }

    /// Returns actions
    pub fn actions(&self) -> &[QueryAction] {
        &self.actions
    }

    /// Return mutable actions
    pub fn actions_mut(&mut self) -> &mut [QueryAction] {
        &mut self.actions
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
        Self {
            matcher: None,
            config,
        }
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
            let mut parts = request.uri().clone().into_parts();

            let Some(path_and_query) = &parts.path_and_query else {
                return Ok((request, response));
            };

            let Some(query) = path_and_query.query() else {
                return Ok((request, response));
            };

            let mut query_map: HashMap<Cow<'_, str>, Cow<'_, str>> =
                form_urlencoded::parse(query.strip_prefix("?").unwrap_or(query).as_bytes())
                    .collect();
            for query_action in &self.config.actions {
                let query_param = query_action.name().as_str();
                match query_action.action() {
                    RewriteAction::Set if let Some(param_value) = query_action.value() => {
                        query_map.insert(query_param.into(), param_value.as_str().into());
                    }
                    RewriteAction::Add if let Some(param_value) = query_action.value() => {
                        // TODO: Handle repeating params
                        query_map.insert(query_param.into(), param_value.as_str().into());
                    }
                    RewriteAction::Delete if query_map.contains_key(query_param) => {
                        query_map.remove(query_param);
                    }
                    RewriteAction::Replace if let Some(find_value) = query_action.value() => {
                        let query_param_value = query_map.get_mut(query_param);
                        if let Some(query_value) = query_param_value {
                            let regex = Regex::new(find_value)
                                .map_err(|e| VetisError::hook(e.to_compact_string()))?;
                            if regex.is_match(find_value)
                                && let Some(replacement) = query_action.replacement()
                            {
                                *query_value = Cow::Borrowed(replacement.as_str());
                            }
                        }
                    }
                    _ => {}
                }
            }

            let query_string = query_map
                .iter()
                .fold(Vec::new(), |mut acc, value| {
                    acc.push(format!("{}={}", value.0, value.1));
                    acc
                })
                .join("&");
            let new_path_and_query = format!("{}?{}", path_and_query.path(), query_string);
            let new_path_and_query = new_path_and_query
                .parse::<PathAndQuery>()
                .map_err(|e| VetisError::hook(e.to_compact_string()))?;
            parts.path_and_query = Some(new_path_and_query);

            *request.uri_mut() =
                Uri::from_parts(parts).map_err(|e| VetisError::hook(e.to_compact_string()))?;

            Ok((request, response))
        };

        Box::pin(future)
    }
}
