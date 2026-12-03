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

/// Screens the app lays out on: the panel, then TV windows of other shapes
/// (`X-Gh0st-Screen=any`). `None` is the panel's own 320x170.
const SCREENS: [Option<(i32, i32)>; 4] = [None, Some((640, 360)), Some((1280, 720)), Some((480, 480))];

/// Builds each scene's Driver on `screen`, fully (jobs run), then hands it over.
fn each_scene(screen: Option<(i32, i32)>, mut each: impl FnMut(&str, &mut Driver)) {
    let new = || match screen {
        None => Driver::new(Home::new()),
        Some((w, h)) => Driver::sized(Home::new(), w, h),
    };
    // The prompt before any search.
    each("prompt", new().keys("s"));

    // Results from the fake ProxyNova: Search on top, passwords under each email.
    unsafe { std::env::set_var("LEEK_CURL", fake("fake-curl.sh")) };
    let mut shown = new();
    shown.keys("s\ntype example.com\nenter").jobs(2000);
    each("results", &mut shown);

    // One hit pinned to the top (Enter on the focused hit).
    let mut pinned = new();
    pinned.keys("s\ntype example.com\nenter").jobs(2000);
    pinned.frame();
    pinned.keys("enter");
    each("pinned", &mut pinned);

    // The same, passwords hidden (the v toggle).
    let mut masked = new();
    masked.keys("s\ntype example.com\nenter").jobs(2000);
    masked.keys("v");
    each("masked", &mut masked);

    // A network failure.
    unsafe { std::env::set_var("LEEK_CURL", fake("fake-curl-offline.sh")) };
    let mut offline = new();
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
    each_scene(None, |name, d| save(d, &out, name));
    let tv = out.join("tv");
    std::fs::create_dir_all(&tv).unwrap();
    for (w, h) in SCREENS.into_iter().flatten() {
        each_scene(Some((w, h)), |name, d| save(d, &tv, &format!("{name}-{w}x{h}")));
    }
    println!("wrote {}", out.display());
}

/// Every scene, on every screen, in every palette, under the design lint.
#[test]
fn every_scene_keeps_the_design_rules() {
    let mut found = Vec::new();
    for screen in SCREENS {
        each_scene(screen, |name, d| {
            for p in gh0st_app::gfx::theme::PALETTES {
                d.palette(p.name);
                found.extend(
                    d.lint()
                        .into_iter()
                        .map(|f| format!("{name} {screen:?} {}: {f}", p.name)),
                );
            }
        });
    }
    assert!(found.is_empty(), "{found:#?}");
}
