//! LeekSearch: an on-device search for leaked credentials, built on SDK v1.
//!
//! A clean-room reimplementation of the idea behind JoelGMSec/LeakSearch, as a
//! Cardputer Zero app: type a keyword, query ProxyNova COMB or a local combo
//! file, and work the hits on the device.

pub mod app;
pub mod local;
pub mod model;
pub mod proxynova;

pub use app::Home;

/// The app entry point: runs the real SDK loop, never returns.
pub fn start() -> ! {
    gh0st_app::run(Home::new())
}
