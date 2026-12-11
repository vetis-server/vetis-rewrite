use crate::strip::StripRewriteHookConfig;

#[test]
#[should_panic = "Config(Hook(\"Target cannot be empty!\"))"]
fn strip_rewrite_test_invalid_target_config() {
    StripRewriteHookConfig::builder()
        .target("")
        .build()
        .unwrap();
}
