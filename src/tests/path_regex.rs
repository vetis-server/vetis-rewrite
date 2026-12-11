use crate::path_regex::{PathRegexRewriteHook, PathRegexRewriteHookConfig};
use bolero::{Driver, TypeGenerator, check};
use deboa_tokio::HttpBody;
use http::Uri;
use regex::Regex;
use std::str::FromStr;
use vetis::{Request, hook::Hook};

#[derive(Debug)]
struct RewriteCase {
    uri: Uri,
    pattern: String,
    replacement: String,
}

impl TypeGenerator for RewriteCase {
    fn generate<D: Driver>(driver: &mut D) -> Option<Self> {
        // Generate 1–4 path segments, giving the regex 1–4 capture groups.
        let mut segment_count = 1;
        for _ in 0..3 {
            if driver.produce::<bool>()? {
                segment_count += 1;
            }
        }

        let mut path = String::new();
        let mut pattern = String::from("^");
        let mut group_refs = Vec::with_capacity(segment_count);

        for index in 1..=segment_count {
            let segment: String = driver
                .produce::<String>()?
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .collect();

            path.push('/');
            path.push_str(&segment);

            // Each path component is one capture group. The class excludes
            // separators and URI query/fragment delimiters.
            pattern.push_str("/([^/?#]*)");
            group_refs.push(format!("${index}"));
        }

        pattern.push('$');
        let replacement = format!("/{}", group_refs.join("/"));

        let uri = Uri::from_str(&path).ok()?;

        Some(Self {
            uri,
            pattern,
            replacement,
        })
    }
}

#[test]
#[should_panic = "Config(Hook(\"Target cannot be empty!\"))"]
fn regex_rewrite_test_invalid_target_config() {
    PathRegexRewriteHookConfig::builder()
        .target("")
        .build()
        .unwrap();
}

#[test]
#[should_panic = "Config(Hook(\"Replacement cannot be empty!\"))"]
fn regex_rewrite_test_invalid_replacement_config() {
    PathRegexRewriteHookConfig::builder()
        .replacement("")
        .build()
        .unwrap();
}

#[test]
fn regex_rewrite_accepts_only_valid_generated_uris() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();

    check!().with_type::<RewriteCase>().for_each(|case| {
        let config = PathRegexRewriteHookConfig::builder()
            .target(&case.pattern)
            .replacement(&case.replacement)
            .build();

        if let Ok(config) = config {
            let hook = PathRegexRewriteHook::new(config);

            let regex =
                Regex::new(&case.pattern).expect("the generated pattern should always be valid");

            let rewritten = regex
                .replace_all(case.uri.path(), case.replacement.as_str())
                .to_string();

            let inner_request = http::Request::builder()
                .uri(case.uri.clone())
                .body(HttpBody::empty())
                .unwrap();

            let request = Request::new(inner_request);

            rt.block_on(async {
                let (request, _response) = hook.handle(request, None).await.unwrap();

                assert_eq!(request.uri().path(), rewritten);
            });
        }
    });
}
