<div align="center">

<img src="assets/icon.png" width="96" alt="LeekSearch">

# LeekSearch

**Find leaked credentials on your CardputerZero.**

Search the ProxyNova COMB corpus or a local combo file, right on the device.

[![License: MIT](https://img.shields.io/badge/License-MIT-7bb661.svg)](LICENSE)
![Platform](https://img.shields.io/badge/CardputerZero-Gh0st%20OS-1f2430)
![SDK](https://img.shields.io/badge/SDK-v1-1f2430)

<img src="assets/results.png" width="520" alt="Results">

</div>

---

## What it does

- **Two sources.** ProxyNova COMB over HTTPS, or a local `.txt` combo file, fully offline.
- **Pin what matters.** Enter pins a hit; pinned rows stay on the home screen across launches.
- **Read at a glance.** Email on top, password beneath. Hide with one key.
- **Copy and export.** Copy a line from the menu, or export the whole set to a file.
- **Honest errors.** Short queries and HTTP failures say what went wrong.

<div align="center">
<img src="assets/prompt.png" width="250" alt="Search">&nbsp;
<img src="assets/pinned.png" width="250" alt="Pinned">&nbsp;
<img src="assets/masked.png" width="250" alt="Hidden">
</div>

## Install

Drop a release build onto the device:

```sh
cargo build --release --target aarch64-unknown-linux-musl
./build-deb.sh            # needs dpkg; produces cpz-leeksearch_1.0.1_arm64.deb
```

Install the `.deb`, or publish it to the CardputerZero Store via `app-builder.json`. It lays out on any screen, including a TV window on Gh0st OS.

## Run on a PC

```sh
printf 's\ntype example.com\nenter\nwait 500\n' | cargo run -- --sim frames
cargo run --example mockups      # renders the screens above
```

## Keys

| Key | Action |
| --- | --- |
| `s` / Search | open the search field |
| Enter | pin or unpin the selected hit |
| `c` | copy the selected line |
| `e` | export |
| `v` | show / hide passwords |
| `d` | switch source |

## License

MIT. Inspired by [JoelGMSec/LeakSearch](https://github.com/JoelGMSec/LeakSearch); a clean-room rewrite, no shared code.
