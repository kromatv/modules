use std::time::{Duration, Instant};

use kroma::db::migrate_store;
use kroma::db::testing::{temp_pool, TempPool};
use kroma::primitives::now_ms;

use super::builtin::{builtin_row, install_definition, serve};
use super::{port_query, DbHost};
use crate::{admin, db};

const PACED_DEF: &str = r#"
id: local
name: Local Tracker
requestDelay: 0.3
caps:
  modes:
    search: [q]
search:
  paths:
    - path: /search
  rows:
    selector: "tr.r"
  fields:
    title:
      selector: "td.title"
    guid:
      selector: "td.title"
"#;

fn paced_pool() -> TempPool {
    let pool = temp_pool("indexer-lib-paced");
    migrate_store(&pool, kroma::id!(), db::MIGRATIONS, db::STEPS).unwrap();
    pool
}

fn next_allowed_after(definition: &str, answer: &'static [u8], content_type: &'static str) -> i64 {
    let pool = paced_pool();
    let host = DbHost::with_store((*pool).clone());
    install_definition(&host, "paced-def", definition);
    let row = builtin_row("builtin-429", "paced-def", serve(answer, content_type));
    let one_instance = admin::build_builtin_session(&host, &pool, &row, None).unwrap();

    let outcome = one_instance.search(&port_query(), &[2000]);

    assert_eq!(outcome.errors.len(), 1, "{:?}", outcome.errors);
    let asked = "SELECT next_allowed_at FROM indexer_pace WHERE id = 'builtin-429'";
    pool.query_row(asked, [], |row| row.get(0)).unwrap()
}

#[test]
fn a_tracker_that_answers_429_is_left_alone_by_the_next_instance_too() {
    let document = br#"<error code="429" description="slow down"/>"#;

    let next_allowed = next_allowed_after(PACED_DEF, document, "text/xml");

    assert!(next_allowed > now_ms() + 50_000);
}

#[test]
fn a_feed_whose_web_server_answers_429_with_a_page_is_left_alone_too() {
    let feed = PACED_DEF.replace("path: /search", "{path: /search, response: {type: xml}}");
    let page = b"<html><head><title>429 Too Many Requests</title></head><body></body></html>";

    let next_allowed = next_allowed_after(&feed, page, "text/html");

    assert!(next_allowed > now_ms() + 50_000);
}

#[test]
fn two_instances_keep_a_trackers_request_delay_between_them() {
    let pool = paced_pool();
    let host = DbHost::with_store((*pool).clone());
    install_definition(&host, "paced-def", PACED_DEF);
    let base = serve(b"d8:announce9:udp://x:0e", "application/x-bittorrent");
    let row = builtin_row("builtin-paced", "paced-def", base.clone());
    let url = format!("{base}/dl/1.torrent");
    let one_instance = admin::build_builtin_session(&host, &pool, &row, None).unwrap();
    let another_instance = admin::build_builtin_session(&host, &pool, &row, None).unwrap();

    let started = Instant::now();
    one_instance.fetch_torrent(&url).unwrap();
    another_instance.fetch_torrent(&url).unwrap();
    let elapsed = started.elapsed();

    assert!(elapsed >= Duration::from_millis(250), "{elapsed:?}");
}
