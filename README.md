# LeekSearch

Search breach data for leaked credentials on the M5Stack CardputerZero, running
[Gh0st OS](https://github.com/therezor/CardPuterZeroOS). An on-device GUI built
on SDK v1.

Type a user, domain or email. LeekSearch queries the ProxyNova COMB corpus, or
searches a local combo file, and lists the `user:password` hits. Reveal a
password, copy a line, or export the set.

A clean-room reimplementation of the idea behind
[JoelGMSec/LeakSearch](https://github.com/JoelGMSec/LeakSearch). No code is
shared; only the public ProxyNova endpoint.

## Use

- **Find** (key 6 or `s`): type the keyword, Enter runs the search.
- **Source** (`d`): switch between ProxyNova and a local combo file. Picking a
  file opens the system chooser.
- **Show passwords** (`v`): reveal or mask. Masked by default.
- **Copy line** (`c`, or Enter on a row): the selected `user:password` to the
  clipboard.
- **Export** (`e`): write every hit to a file.
- **Max results** (`n`): how many to fetch (default 20).
- **Proxy** (`p`): an optional HTTP/S proxy for the ProxyNova request.

## Privacy

ProxyNova mode sends the keyword you type to `api.proxynova.com` over HTTPS.
Local-file mode never touches the network. Use LeekSearch for authorised testing
and for checking your own exposure.

## Build

```sh
cargo test                                             # grep + fake-curl end to end
cargo run --example mockups                            # mockups/*.png
printf 'type example.com\nenter\nwait 500\n' | cargo run -- --sim frames
rustup target add aarch64-unknown-linux-musl
cargo build --release --target aarch64-unknown-linux-musl
./build-deb.sh                                         # leeksearch_1.0.0_arm64.deb
```

Install the `.deb` on a device, or publish it to the CardputerZero Store with
the `store` section in `app-builder.json`.

## License

MIT. See `LICENSE`. The SDK's own notices are in `gh0st-app-NOTICES.txt`.
