# Architecture

Pirate Signal Torrent is one Rust process with no web view and no background service.
The window is drawn with [egui](https://github.com/emilk/egui), torrents run on
[librqbit](https://github.com/ikatson/rqbit), and video is decoded by a bundled,
trimmed FFmpeg. macOS (Apple Silicon) and Windows (x64) build from the same sources.

For how it should look, see [DESIGN.md](DESIGN.md). For working rules, see
[AGENTS.md](AGENTS.md).

## Overview

```mermaid
flowchart LR
  UI["UI thread<br/>app, design"]
  Engine["Engine thread<br/>engine"]
  Stream["Stream server<br/>streaming"]
  Player["Player threads<br/>player"]
  Search["Search tasks<br/>search"]
  Peers(("Peers"))
  Indexes(("Indexes"))
  Disk[("Session files<br/>and downloads")]

  UI -- "Command" --> Engine
  Engine -- "Snapshot, notices" --> UI
  Engine <--> Peers
  Engine <--> Disk
  Engine -- "starts" --> Stream
  Stream -- "loopback HTTP" --> Player
  Player -- "pictures, timeline" --> UI
  UI -- "query" --> Search
  Search -- "results" --> UI
  Search <--> Indexes
```

The UI thread never waits for the network, the disk engine, or a decoder. It sends
commands, reads the latest immutable state, and draws.

## Modules

All paths are under `native/src/`. Dependencies point from the UI, engine, and search
toward `model` and `config`, never back into the UI.

| Module | Owns |
| --- | --- |
| `main.rs` | Startup, the session lock, the native window, and the `--search` diagnostic CLI |
| `app.rs` | UI state, navigation, shortcuts, and the frame update |
| `app/shell.rs` | Header, page hero, status deck, footer, and notices |
| `app/library.rs`, `app/discover.rs` | The two pages |
| `app/dialogs.rs`, `app/details.rs` | Add, Remove, and Preferences; the detail drawers |
| `app/playback.rs`, `app/monitor.rs`, `app/cinema.rs` | Choosing a video, the stream monitor, and the player screen |
| `design.rs`, `design/` | Colors, type, controls, the receiver parts, and icons |
| `engine.rs` | Torrent worker, commands, metadata, and recovery |
| `streaming.rs`, `streaming/` | Local video server, read-ahead reserve, and MP4 duration probe |
| `player.rs`, `player/` | FFmpeg wrappers, playback threads, the picture, and sound output |
| `search.rs`, `search/` | Providers and mirrors, query matching, response parsing, and the cache |
| `model.rs` | Shared data and pure presentation calculations |
| `config.rs` | Paths, settings, the session lock, and atomic writes |
| `platform.rs` | Small macOS and Windows differences, such as reveal in Finder |

## Engine

`Engine::start` spawns one thread with its own Tokio runtime. A single `Worker` on it
owns the librqbit session and all mutable torrent state, so nothing else needs to lock
them.

- **In:** the UI sends a `Command` (add, pause, resume, remove, stream, and so on).
- **Out:** every 500 ms and after each command, the worker publishes a new
  `Arc<Snapshot>`. The UI clones the `Arc`, not the torrents or file lists.
- **Notices:** command results and errors travel over a separate channel and appear as
  notices.

Adding a torrent first resolves its metadata, caches the `.torrent` file, and then
starts the download. Restarts use that cache, so a restored library does not depend on
peers to supply metadata again. Peers connect on a port from 42800 to 42899.

## Streaming

Playing a video does not wait for the download. The engine starts one stream at a time:

1. `streaming` opens a listener on the loopback interface with a random token in the
   URL. It answers `GET` and `HEAD` requests with byte ranges from that one file only.
2. Each request reads through librqbit, which moves the needed pieces to the front of
   the queue. Only verified data is served.
3. A reserve reads ahead of the player. It starts at 4–64 MiB, then aims for 60–120
   seconds of video (32–256 MiB). It grows at once when speed drops and shrinks slowly
   when speed recovers.

Starting another stream, pausing or removing the torrent, or quitting ends the stream.
Closing the player also ends it, but the download continues.

## Player

`player` plays the loopback URL with four threads: one reads packets, one decodes video,
one decodes audio, and the sound device's own thread plays it. The UI takes the current
picture and a `Timeline` from shared state.

- `player/media.rs` owns every FFmpeg pointer. Each is freed by exactly one wrapper.
- A seek raises an epoch number. Work from an older epoch is discarded, which also
  cancels a read that is waiting for a missing piece.
- H.264, HEVC, and VP9 use video hardware when it is available. HDR is tone mapped.
- Sound goes through Audio Queue Services on macOS and WASAPI on Windows.
- `scripts/build-ffmpeg.sh` builds FFmpeg, dav1d, and (on Windows) zlib as static
  libraries. The build stays LGPL-only, and HTTP to the loopback server is the only
  protocol it needs.

## Search

Typing schedules a search after 400 ms. A new query cancels the previous task, and
responses with an old request number are dropped.

| Source | Where results come from |
| --- | --- |
| Pirate Bay | apibay.org |
| YTS | Its API host, then the site itself |
| TV shows | TVmaze finds the show, then EZTV and its mirrors list episodes. If EZTV fails, a TV-only search uses Pirate Bay's TV categories |
| FitGirl | The site's WordPress API, then its RSS feed. Seed counts come from public trackers |

Sources run at the same time, and one failure becomes a warning beside the other results.
`search/matching.rs` tries a few wordings of the query, drops results that do not match,
and ranks the rest. Responses are limited to 8 MB, requests to 10 seconds, and each source
to 35 seconds. The cache keeps 64 complete responses for five minutes.

## Saved data

The app and its data folder still use the name Torrent Desktop. Renaming the folder needs a
migration, or existing libraries would appear empty.

| Platform | Folder |
| --- | --- |
| macOS | `~/Library/Application Support/Torrent-Desktop/` |
| Windows | `%LOCALAPPDATA%\Torrent Desktop\data\` |

| File | Contents |
| --- | --- |
| `settings.json` | Download folder, theme, and whether the old session was imported |
| `torrents.json` | Each torrent's magnet link, destination, date, and paused state |
| `metadata/<infohash>.torrent` | Cached torrent files |
| `session.lock` | Stops a second copy from opening the same session |

JSON and metadata are written to a temporary file, flushed, and renamed into place. A file
that cannot be read is reported and left untouched.

| Variable | Effect |
| --- | --- |
| `TORRENT_DATA_DIR` | Uses another data folder. Downloads still go to the folder in its settings |
| `TORRENT_SEARCH_BASE` | Sends every search request to a local fixture server |
| `RUST_LOG` | Sets the log level. The default is `warn` |

## Builds and tests

- `scripts/build-macos.sh` makes an ad hoc signed `dist/Torrent.app`.
  `scripts/build-windows.ps1` makes a portable ZIP and its checksum.
- [`build.yml`](.github/workflows/build.yml) checks formatting, runs Clippy and the tests,
  and packages both platforms. It does not publish releases.
- Unit tests sit beside the code. `native/tests/core.rs` covers saved state, file layout,
  removal, and a real transfer between local peers. `native/tests/media/` holds one short
  clip per supported format.
- `scripts/check-search.py` runs the real search client against
  [local HTTP fixtures](postman/simulations/discovery.context.md).

More detail: [Windows builds and release checks](docs/windows.md) and
[size and optimization measurements](docs/optimization.md).
