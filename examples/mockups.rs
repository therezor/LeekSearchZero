//! LeekSearch's real pages into mockups/. A fake curl (`LEEK_CURL`) gives the
//! same hits every run. From the repo root:
//!
//!     cargo run --example mockups

use gh0st_app::testing::Driver;
use leeksearch::Home;
use std::path::{Path, PathBuf};

fn fake(name: &str) -> String {
    format!("{}/tests/{name}", env!("CARGO_MANIFEST_DIR"))
}

/// Builds each scene's Driver, fully (jobs run), then hands it over.
fn each_scene(mut each: impl FnMut(&str, &mut Driver)) {
    // The prompt before any search.
    each("prompt", Driver::new(Home::new()).keys("s"));

    // Results from the fake ProxyNova: Search on top, passwords under each email.
    unsafe { std::env::set_var("LEEK_CURL", fake("fake-curl.sh")) };
    let mut shown = Driver::new(Home::new());
    shown.keys("s\ntype example.com\nenter").jobs(2000);
    each("results", &mut shown);

    // One hit pinned to the top (Enter on the focused hit).
    let mut pinned = Driver::new(Home::new());
    pinned.keys("s\ntype example.com\nenter").jobs(2000);
    pinned.frame();
    pinned.keys("enter");
    each("pinned", &mut pinned);

    // The same, passwords hidden (the v toggle).
    let mut masked = Driver::new(Home::new());
    masked.keys("s\ntype example.com\nenter").jobs(2000);
    masked.keys("v");
    each("masked", &mut masked);

    // A network failure.
    unsafe { std::env::set_var("LEEK_CURL", fake("fake-curl-offline.sh")) };
    let mut offline = Driver::new(Home::new());
    offline.keys("s\ntype example.com\nenter").jobs(2000);
    each("offline", &mut offline);
}

fn save(d: &mut Driver, out: &Path, name: &str) {
    d.save(&out.join(format!("{name}.png"))).unwrap();
}

#[cfg_attr(test, allow(dead_code))]
fn main() {
    let out = PathBuf::from("mockups");
    std::fs::create_dir_all(&out).unwrap();
    each_scene(|name, d| save(d, &out, name));
    println!("wrote {}", out.display());
}

/// Every scene, in every palette, under the design lint.
#[test]
fn every_scene_keeps_the_design_rules() {
    let mut found = Vec::new();
    each_scene(|name, d| {
        for p in gh0st_app::gfx::theme::PALETTES {
            d.palette(p.name);
            found.extend(
                d.lint()
                    .into_iter()
                    .map(|f| format!("{name} {}: {f}", p.name)),
            );
        }
    });
    assert!(found.is_empty(), "{found:#?}");
}
