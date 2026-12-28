use std::time::Duration;

use super::super::test_support::{serve, store_for, tarball, TempStore, DEMO_YML};
use super::*;

const LONGEST_TICK_OF_A_FILE_DATE: Duration = Duration::from_millis(20);

fn a_store_holding(definitions: &[(&str, &str)]) -> TempStore {
    let store = store_for(String::new());
    for (file, name) in definitions {
        write(&store, file, name);
    }
    store
}

fn write(store: &TempStore, file: &str, name: &str) {
    std::fs::write(store.dir().join(file), format!("id: x\nname: {name}")).unwrap();
}

fn names(store: &TempStore) -> Vec<String> {
    let listed = store.list().unwrap();
    listed.into_iter().map(|meta| meta.name).collect()
}

#[test]
fn a_list_asked_again_reads_no_definition() {
    let store = a_store_holding(&[("a.yml", "Apple"), ("z.yml", "Zebra")]);
    let first = names(&store);
    write(&store, "a.yml", "Changed behind its back");

    let second = names(&store);

    assert_eq!(first, ["Apple", "Zebra"]);
    assert_eq!(second, first);
}

#[test]
fn a_definition_added_or_taken_away_shows_in_the_next_list() {
    let store = a_store_holding(&[("a.yml", "Apple")]);
    let before = names(&store);

    std::thread::sleep(LONGEST_TICK_OF_A_FILE_DATE);
    write(&store, "b.yml", "Banana");
    let once_added = names(&store);
    std::thread::sleep(LONGEST_TICK_OF_A_FILE_DATE);
    std::fs::remove_file(store.dir().join("a.yml")).unwrap();
    let once_taken = names(&store);

    assert_eq!(before, ["Apple"]);
    assert_eq!(once_added, ["Apple", "Banana"]);
    assert_eq!(once_taken, ["Banana"]);
}

#[test]
fn a_sync_leaves_the_list_ready_for_the_first_visit() {
    let bytes = tarball(&[("Indexers-master/definitions/v11/demo.yml", DEMO_YML)]);
    let store = store_for(serve(200, bytes));

    store.sync().unwrap();

    let ready = store.listed().unwrap();
    assert_eq!(Some(ready.folder_changed_at), store.folder_changed_at());
    assert_eq!(ready.definitions[0].name, "Demo Tracker");
}

#[test]
fn a_list_that_was_cut_short_is_written_again() {
    let store = a_store_holding(&[("a.yml", "Apple")]);
    std::fs::write(store.dir().join(LISTED_FILE), "{\"definitions\":[").unwrap();

    let listed = names(&store);

    assert_eq!(listed, ["Apple"]);
    assert_eq!(store.listed().unwrap().definitions.len(), 1);
}

#[test]
fn a_list_that_cannot_be_kept_is_still_given() {
    let store = a_store_holding(&[("a.yml", "Apple")]);
    std::fs::create_dir(store.dir().join(LISTED_FILE)).unwrap();

    assert_eq!(names(&store), ["Apple"]);
}
