<div align="center">

<img src="native/assets/Torrent.iconset/icon_128x128@2x.png" width="112" alt="Pirate magnet logo">

# Pirate Signal Torrent

**Find it, download it, and watch it before it finishes.**<br>
The native torrent client of the [Pirate Signal](https://github.com/korebhaumik/pirate-signal) suite, for macOS and Windows.

[Download](https://github.com/korebhaumik/pirate-signal-torrent/releases) ·
[Build](#build-from-source) ·
[Playback guide](docs/playback.md) ·
[Architecture](ARCHITECTURE.md) ·
[Design](DESIGN.md)

<picture><img src="docs/media/torrent-demo.webp" width="900" alt="Animated demo: one search across Pirate Bay, YTS, TV shows, and FitGirl, then each index on its own, streaming a film while it downloads, checking that the speed keeps up, adding a magnet link and a torrent file, filtering the library, resuming after a restart, and switching between dark and light"></picture>

</div>

## Watch while it downloads

Press **Stream** and the built-in player starts while the rest arrives. It plays MKV, MP4,
HEVC, AV1, DTS, and more without a codec pack.

<img src="docs/screenshots/player.webp" width="900" alt="Built-in player showing the buffered range and download speed">

## Search in one place

Look through Pirate Bay, YTS, TV shows, and FitGirl together, ranked by how well they match.

<img src="docs/screenshots/discover.webp" width="900" alt="Search results from several indexes">

## Dark or light

<img src="docs/screenshots/library.webp" width="900" alt="Library with downloading, seeding, and paused torrents">

<img src="docs/screenshots/library-light.webp" width="900" alt="Library in the light theme">

## Also in the box

- Magnet links, infohashes, and `.torrent` files, with drag and drop.
- Downloads and seeds resume where they left off after a restart.
- A floating stream monitor that shows whether your speed can keep up.
- Written in Rust. No browser engine or Node.js.

## Get it

Download the ZIP for macOS (Apple Silicon) or Windows 10/11 (x64) from
[Releases](https://github.com/korebhaumik/pirate-signal-torrent/releases). The builds are not notarized
or signed by a known publisher, so your system may ask you to confirm the first launch.
Releases can be older than `main`; build from source for the newest features.

## Build from source

**macOS** needs [Rust](https://rustup.rs), Xcode's command line tools, Python 3.10 or later, and Ninja.

```sh
brew install ninja
./scripts/build-macos.sh release
open dist/Torrent.app
```

**Windows** needs a few more tools. Install the
[prerequisites](docs/windows.md#build-and-distribute), then run this in PowerShell:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-windows.ps1 release
```

The first build also compiles the video decoders, which takes several minutes.

## Shortcuts

| Keys | Action |
| --- | --- |
| **⌘K** | Add a torrent |
| **⌘O** | Choose a `.torrent` file |
| **⌘F** | Search or filter |
| **⌘,** | Preferences |
| **Space**, **← / →**, **M**, **F** | Pause, skip 10 seconds, mute, and fullscreen in the player |

Use **Ctrl** instead of **⌘** on Windows. Downloads go to `Downloads/Torrent` unless you change
the folder in Preferences.

## Contributing

Start with [AGENTS.md](AGENTS.md) for working rules and checks, then
[ARCHITECTURE.md](ARCHITECTURE.md) and [DESIGN.md](DESIGN.md).

## License

[MIT](LICENSE). The bundled video libraries and fonts keep their own licenses, which ship with
each download.
