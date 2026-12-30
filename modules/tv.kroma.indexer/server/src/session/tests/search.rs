use super::fake_tracker::{FakeTracker, Pages};
use super::site::dune;
use crate::SearchOutcome;

fn searched(kind: &str, pages: Pages) -> SearchOutcome {
    let tracker = FakeTracker::serving(pages);
    let (session, _dir) = tracker.session(&format!(
        "search:\n  paths:\n    - {{path: /a, response: {{type: {kind}}}}}\n    - {{path: /b, method: post, response: {{type: {kind}}}}}\n  rows: {{selector: item}}\n  fields:\n    title: {{selector: title}}\n    guid: {{selector: guid}}\n"
    ));
    session.search(&dune(), &[])
}

const ITEM: &str = "<rss><item><title>Dune</title><guid>1</guid></item></rss>";
const TWO_ITEMS: &str = "<rss><item><title>Dune</title><guid>1</guid></item><item><title>Dune Two</title><guid>2</guid></item></rss>";

#[test]
fn a_release_two_paths_answer_is_kept_once() {
    let outcome = searched("xml", &[("GET /a", ITEM), ("POST /b", TWO_ITEMS)]);

    let titles: Vec<_> = outcome.releases.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(titles, ["Dune", "Dune Two"]);
    assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
}

#[test]
fn a_path_the_tracker_refuses_leaves_what_the_other_one_answered() {
    let outcome = searched(
        "xml",
        &[
            ("GET /a", r#"<error code="100" description="Bad key"/>"#),
            ("POST /b", ITEM),
        ],
    );

    assert_eq!(outcome.releases.len(), 1);
    assert_eq!(outcome.errors, ["Demo: tracker error 100: Bad key"]);
}

#[test]
fn an_answer_that_does_not_parse_is_reported_as_one() {
    let outcome = searched("json", &[("GET /a", "{"), ("POST /b", "[]")]);

    assert!(outcome.releases.is_empty());
    assert_eq!(outcome.errors.len(), 1);
    assert!(
        outcome.errors[0].starts_with("Demo: parse: "),
        "{:?}",
        outcome.errors
    );
}

#[test]
fn an_answer_with_no_row_is_an_empty_result_and_no_error() {
    let outcome = searched(
        "xml",
        &[
            ("GET /a", r#"<rss><newznab:response total="0"/></rss>"#),
            ("POST /b", "<rss></rss>"),
        ],
    );

    assert!(outcome.releases.is_empty());
    assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
}

const TOO_MANY: &str = "<html>\n<head><title>429 Too Many Requests</title></head>\n<body><center><h1>429 Too Many Requests</h1></center></body>\n</html>";

#[test]
fn a_page_where_a_feed_was_asked_for_is_a_refusal_and_not_an_empty_result() {
    let outcome = searched("xml", &[("GET /a", TOO_MANY), ("POST /b", ITEM)]);

    assert_eq!(outcome.releases.len(), 1);
    assert_eq!(outcome.errors.len(), 1, "{:?}", outcome.errors);
    assert!(
        outcome.errors[0].starts_with("Demo: the indexer answered a page, not xml: "),
        "{:?}",
        outcome.errors
    );
}

#[test]
fn a_feed_a_browser_wrapped_in_a_page_is_still_read() {
    const WRAPPED: &str = "<html><body><div><rss><item><title>Dune</title><guid>1</guid></item></rss></div></body></html>";
    const EMPTY: &str = r#"<html><body><div><rss><newznab:response offset="0" total="0"/></rss></div></body></html>"#;

    let outcome = searched("xml", &[("GET /a", WRAPPED), ("POST /b", EMPTY)]);

    assert_eq!(outcome.releases.len(), 1);
    assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
}

#[test]
fn a_scraped_page_with_no_row_is_an_empty_result() {
    let outcome = searched(
        "html",
        &[("GET /a", TOO_MANY), ("POST /b", "<html></html>")],
    );

    assert!(outcome.releases.is_empty());
    assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
}
