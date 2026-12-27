# Watch while downloading

Choose **Stream** on a video search result or in its details. This adds the
torrent to your library or reuses an existing download. A single video starts
automatically. For a season or a pack, choose **Play** beside the episode you
want. You can also open torrent details and choose **Stream** beside a video
under Files. Resume paused downloads first.

## Supported video

Video plays inside Pirate Signal Torrent. The app bundles its own decoders on macOS
and Windows, so no separate player or codec pack is needed:

- **Files:** MKV, WebM, MP4, MOV, AVI, WMV, TS, M2TS, and MPEG.
- **Video:** H.264, HEVC, AV1, VP9, VP8, MPEG-1/2/4 (including Xvid and DivX),
  WMV, VC-1, and Theora, with 10-bit color. HDR10 and HLG are converted to
  standard brightness. H.264, HEVC, and VP9 use video hardware
  when the Mac or PC supports it.
- **Audio:** AAC, AC-3, E-AC-3, DTS, TrueHD, FLAC, ALAC, Opus, Vorbis, MP3, WMA,
  and PCM, mixed to stereo.

The player uses the file's default audio track and does not show subtitles yet.
Dolby Vision files without an HDR10 layer play with wrong colors.

If a file cannot be decoded, you can opt to open the same stream in an installed
external player.

## Controls

**Red** on the seek bar shows elapsed video. **Green** marks time ranges
loaded by the player, including separate ranges after a seek. The buffered
seconds count stops at the first gap ahead of the playhead. Click or drag
to seek. Press **Space** to pause or resume, **← / →** to jump 10 seconds,
**M** to mute and **F** for fullscreen. **Esc** leaves fullscreen or returns
to the library. Fullscreen shows only the video; move the mouse or
press **Tab** to bring the controls back for two seconds. Playback continues in the background until you close the player
with **×**. Select the play icon in the stream monitor to return to the video.

## Buffering and speed

The player receives a temporary, file-specific localhost URL. Pirate Signal Torrent
starts with a speed-dependent target of 4–64 MiB of contiguous verified video,
limited to the file size. During playback it adjusts read-ahead every second,
aiming for roughly 60–120 seconds (32–256 MiB) ahead of the player's requests.
A speed drop increases the target quickly. Sustained recovery reduces it gradually.
The reserve uses downloaded pieces on disk.

The library stream monitor shows the same buffered seconds as the built-in
player. During startup or external playback it estimates seconds from contiguous
verified pieces in the read-ahead window. The bar tracks the reserve target.
Choose **Float** for a compact always-on-top window, **Dock** to return it,
or **Stop stream** to disconnect the player and keep downloading.

**Speed sufficient** means the torrent is downloading at least 25% faster than
estimated demand. **Little headroom** means it currently keeps up with less margin.
**Too slow** means it falls short. The built-in player uses the file size and duration
to estimate average demand. During startup, for MP4 and MOV with a readable movie
header in the first 4 KiB the app uses duration to estimate average bitrate.
Otherwise it assumes an hour of video and refines the estimate using the player's
read rate. Seeking starts a new read window. Other files in the torrent can
contribute to the speed estimate, and missing pieces can still cause stalls.

## When a stream ends

The entire torrent continues downloading, including other episodes,
even after you close the player or cancel startup. Starting another stream,
pausing or removing the torrent, or quitting Pirate Signal Torrent ends the stream.
The temporary URL stays active while the stream is open, including during pauses.
