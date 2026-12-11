use crate::replace::ReplaceRewriteHookConfig;

#[test]
#[should_panic = "Config(Hook(\"Target cannot be empty!\"))"]
fn replace_test_invalid_target_config() {
    ReplaceRewriteHookConfig::builder()
        .target("")
        .build()
        .unwrap();
}

#[test]
#[should_panic = "Config(Hook(\"Replacement cannot be empty!\"))"]
fn replace_test_invalid_replacement_config() {
    ReplaceRewriteHookConfig::builder()
        .replacement("")
        .build()
        .unwrap();
}
