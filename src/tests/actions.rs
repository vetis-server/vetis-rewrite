use crate::action::{RewriteAction, header_action::HeaderAction, query_action::QueryAction};
use caramelo::{expect, matchers::eq};
use vetis::VetisTestResult;

#[test]
#[should_panic = "Config(Hook(\"Please provide a valid query param name\"))"]
fn test_invalid_name_query_action() {
    QueryAction::builder()
        .action(RewriteAction::Add)
        .value("test")
        .build()
        .unwrap();
}

#[test]
#[should_panic = "Config(Hook(\"Missing value\"))"]
fn test_invalid_value_query_action() {
    QueryAction::builder()
        .action(RewriteAction::Add)
        .name("test")
        .build()
        .unwrap();
}

#[test]
#[should_panic = "Config(Hook(\"Missing replacement\"))"]
fn test_invalid_replacement_query_action() {
    QueryAction::builder()
        .action(RewriteAction::Replace)
        .name("test")
        .value("test")
        .build()
        .unwrap();
}

#[test]
fn test_query_actions() -> VetisTestResult<()> {
    let actions = [RewriteAction::Set, RewriteAction::Add];
    for action in actions {
        let base_action = QueryAction::builder()
            .action(action)
            .name("test")
            .value("test")
            .build()?;

        expect(base_action.action()).to_be(eq(&action));
        expect(base_action.name().to_string()).to_be(eq("test".to_string()));
        expect(&base_action.value().map(|val| val.to_string()))
            .to_be(eq(&Some("test".to_string())));
    }
    Ok(())
}

#[test]
fn test_header_actions() -> VetisTestResult<()> {
    let actions = [RewriteAction::Set, RewriteAction::Add];
    for action in actions {
        let base_action = HeaderAction::builder()
            .action(action)
            .name("test")
            .value("test")
            .build()?;

        expect(base_action.action()).to_be(eq(&action));
        expect(base_action.name().to_string()).to_be(eq("test".to_string()));
        expect(&base_action.value().map(|val| val.to_string()))
            .to_be(eq(&Some("test".to_string())));
    }
    Ok(())
}
