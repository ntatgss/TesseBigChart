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

The Windows x64 preview (v0.6.0-rc.39) is available from the [download page](https://bigchart.tesse.tech/#download). The page links to the installer, its SHA-256 checksum and the corresponding source. macOS and Linux packages are coming soon.

## Build from source

Requirements and platform-specific dependencies are described in [BUILDING.md](BUILDING.md). To build the desktop application with Rust and Cargo:

```sh
cargo build --release --locked --bin TesseBigChart
```

On Windows, run this command in a Visual Studio C++ Build Tools environment with the Windows SDK installed. On macOS and Linux, packaging and distribution are still being adapted for Tesse BigChart.

## macOS and Linux preview packages

Run **macOS and Linux preview packages** from the repository's GitHub Actions tab, selecting the branch or tag to build. The run uploads macOS disk images and zip files for Apple Silicon and Intel, plus Linux tarballs and Flatpak bundles for x64 and arm64. Download them from the completed run's artifacts; this workflow does not publish a release.

The macOS preview is unsigned and not notarized, so Gatekeeper may block it. Background alerts use the foreground fallback. See [BUILDING.md](BUILDING.md#linux) for Linux installation instructions. These preview builds have not been validated for distribution; release signing and updater trust must be configured for Tesse before launch.

## Origin and license

Tesse BigChart is a modified version of [DegenView](https://github.com/degenview/degenview), originally created by Nico Oelgart and contributors. Tesse Technology modified and rebranded this version in 2026. Copyright notices for the original work remain applicable; Tesse's copyright applies to its own contributions.

The application is distributed under the [GNU General Public License, version 3 only](LICENSE.md) (GPL-3.0-only), without warranty as described in that license. Fonts and other dependencies retain their respective licenses; see [licensing information](docs/licensing.md).
