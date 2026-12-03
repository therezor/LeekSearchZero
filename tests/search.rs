//! End-to-end tests over the real SDK loop. The local path runs real `grep`;
//! the ProxyNova path runs a fake curl (`LEEK_CURL`) that prints canned JSON,
//! the way the OS swaps `passwd`/`unix_chkpwd` in its own test scripts.

use gh0st_app::testing::Driver;
use leeksearch::Home;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

// These tests set the process-global LEEK_CURL and share one scratch path, so
// they run one at a time. Poison from a failed test must not fail the rest.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn fake(name: &str) -> String {
    format!("{}/tests/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn scratch(name: &str, body: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("leeksearch-{}-{name}", std::process::id()));
    std::fs::write(&path, body).unwrap();
    path
}

/// A search over the fake ProxyNova parses hits; the menu copies the raw
/// `user:password` line of the selected row, colon-in-password and all.
#[test]
fn proxynova_lists_and_copies() {
    let _g = serial();
    // SAFETY: serial() keeps any other LEEK_CURL writer out for this test.
    unsafe { std::env::set_var("LEEK_CURL", fake("fake-curl.sh")) };

    let mut d = Driver::new(Home::new());
    d.keys("s\ntype admin\nenter"); // start search, type, submit
    d.jobs(2000); // run the fake curl to the end
    d.frame(); // draw the results so the list knows its length
    d.keys("c"); // Copy command, acts on the focused hit (row 1)

    assert_eq!(d.clipboard(), Some(&b"admin@example.com:hunter2"[..]));

    // The next row's password holds a colon; it must survive the copy whole.
    d.keys("down\nc");
    assert_eq!(d.clipboard(), Some(&b"bob@example.com:p4ss:word"[..]));
}

/// Enter pins the focused hit, and pressing it again unpins.
#[test]
fn enter_pins_and_unpins() {
    let _g = serial();
    unsafe { std::env::set_var("LEEK_CURL", fake("fake-curl.sh")) };

    let mut d = Driver::new(Home::new());
    d.keys("s\ntype admin\nenter");
    d.jobs(2000);
    d.frame();

    d.keys("enter"); // pin the focused hit
    assert_eq!(d.toast(), Some("Pinned"));
    d.keys("enter"); // same row, now pinned -> unpin
    assert_eq!(d.toast(), Some("Unpinned"));
}

/// A query under the minimum never hits the network, and says why.
#[test]
fn short_query_is_refused_locally() {
    let _g = serial();
    unsafe { std::env::set_var("LEEK_CURL", fake("fake-curl.sh")) };

    let mut d = Driver::new(Home::new());
    d.keys("s\ntype ab\nenter");
    d.jobs(500);

    assert_eq!(d.toast(), Some("Type at least 3 characters"));
    assert!(d.clipboard().is_none()); // nothing was fetched
}

/// An HTTP error body becomes a readable message, not "Lookup failed".
#[test]
fn http_error_surfaces_the_reason() {
    let _g = serial();
    unsafe { std::env::set_var("LEEK_CURL", fake("fake-curl-400.sh")) };

    let mut d = Driver::new(Home::new());
    d.keys("s\ntype admin\nenter");
    d.jobs(2000);

    assert_eq!(d.toast(), Some("ProxyNova: query too short"));
}

/// A curl network failure (exit 7) reads as Offline, not a data error.
#[test]
fn proxynova_offline_is_flagged() {
    let _g = serial();
    // SAFETY: serial() keeps any other LEEK_CURL writer out for this test.
    unsafe { std::env::set_var("LEEK_CURL", fake("fake-curl-offline.sh")) };

    let mut d = Driver::new(Home::new());
    d.keys("s\ntype admin\nenter");
    d.jobs(2000);

    assert_eq!(d.toast(), Some("Offline"));
}

/// A local combo file is searched with grep, and the hit copies.
#[test]
fn local_file_search() {
    let _g = serial();
    let path = scratch(
        "combo.txt",
        "noise@other.com:x\ntarget@example.com:s3cret\nmore@other.com:y\n",
    );

    let mut d = Driver::new(Home::new());
    d.keys("d"); // Source command -> file chooser
    assert_eq!(d.picks().len(), 1);
    d.answer_pick(Some(vec![path]));

    d.keys("s\ntype target\nenter");
    d.jobs(2000);
    d.frame(); // draw the results so the list knows its length
    d.keys("c"); // copy the one hit via the menu command

    assert_eq!(d.clipboard(), Some(&b"target@example.com:s3cret"[..]));
}
