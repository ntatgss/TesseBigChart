# Tesse BigChart

A desktop market charting workspace by Tesse Technology, built on the open-source DegenView project. Explore markets, customize charts and run Pine-style indicators on your own computer.

[Website](https://bigchart.tesse.tech) · [Source code](https://github.com/ntatgss/TesseBigChart) · [License](LICENSE.md)

## Features

- Market charts and watchlists, including supported Binance futures markets.
- Drawing tools, chart layouts, indicators and replay.
- Pine Studio for editing and running scripts, including the optional Tesse Edge Pro indicator.
- Price and script alerts, paper trading and portfolio tracking.
- Optional AI assistant and MCP server with configurable permissions. AI features require a supported provider and may incur API charges.

Market data availability varies by provider and symbol. Indicators are analytical tools and do not guarantee results.

## Downloads

The Windows x64 installer has been built and tested locally. Public release downloads for Windows, macOS and Linux will be announced on the website once the corresponding packages and source have been verified. Do not use DegenView release binaries as Tesse BigChart.

## Build from source

Requirements and platform-specific dependencies are described in [BUILDING.md](BUILDING.md). To build the desktop application with Rust and Cargo:

```sh
cargo build --release --locked --bin TesseBigChart
```

On Windows, run this command in a Visual Studio C++ Build Tools environment with the Windows SDK installed. On macOS and Linux, packaging and distribution are still being adapted for Tesse BigChart.

## Origin and license

Tesse BigChart is a modified version of [DegenView](https://github.com/degenview/degenview), originally created by Nico Oelgart and contributors. Tesse Technology modified and rebranded this version in 2026. Copyright notices for the original work remain applicable; Tesse's copyright applies to its own contributions.

The application is distributed under the [GNU General Public License, version 3 only](LICENSE.md) (GPL-3.0-only), without warranty as described in that license. Fonts and other dependencies retain their respective licenses; see [licensing information](docs/licensing.md).

