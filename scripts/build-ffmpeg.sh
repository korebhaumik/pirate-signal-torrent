#!/bin/bash
# Build the static, LGPL-only FFmpeg libraries used by the video player.
# Results are cached by recipe: rerunning is instant until this file changes.
# On Windows, run build-ffmpeg.ps1, which starts this with Visual C++ in MSYS2.
set -euo pipefail
windows=
if [[ "$(uname -s)" != Darwin ]]; then
  windows=1
  # MSYS2 has its own link command, so Visual C++ must come first.
  compiler="$(command -v cl)"
  export PATH="${compiler%/*}:/usr/bin:$PATH"
fi
sha256() { if [[ $windows ]]; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }
cd "$(dirname "$0")/.."
root="$PWD/.tools/ffmpeg"
recipe="$(sha256 scripts/build-ffmpeg.sh | cut -c1-64)"
if [[ -f "$root/recipe" && "$(<"$root/recipe")" == "$recipe" ]]; then
  exit 0
fi

ffmpeg=9.0.1
ffmpeg_sha=cf38e0e28c7e5605942c4a77755349b0145804a397af37eb1fb4c77cb237f635
dav1d=1.5.4
dav1d_sha=686616b7c69eb88d44459391ab25cac13b6647a3b288835c5784e71c1514a5c5
meson=1.13.1
meson_sha=a00d772ab99f1388b360f9641563927261b27856f61d0f34e3efee791967acf7
ninja=1.13.2
ninja_sha=1293f4078278b70d0ee4b6cc8f3a9e030656c9b2f59909970343c4fe76070118
zlib=1.4
zlib_sha=4f11c512053d7bab8d9e9b89bde3575add3e4c50a383b42ef6cb837035fc5a7c

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
prefix="$work/out"
if [[ $windows ]]; then
  export CC=cl
  jobs="$(nproc)"
  python=python
  tools="$work/venv/Scripts"
  # Visual C++ does not understand MSYS2 paths.
  prefix="$(cygpath -m "$prefix")"
else
  # Match LSMinimumSystemVersion in the app bundle.
  export MACOSX_DEPLOYMENT_TARGET=11.0
  # Use Apple's tools even when another toolchain comes first on PATH.
  export CC=/usr/bin/clang AR=/usr/bin/ar NM=/usr/bin/nm RANLIB=/usr/bin/ranlib STRIP=/usr/bin/strip
  jobs="$(sysctl -n hw.ncpu)"
  python=python3
  tools="$work/venv/bin"
fi

fetch() { # url sha256 directory
  curl -sSfL --retry 3 -o "$work/archive" "$1"
  printf '%s  %s\n' "$2" "$work/archive" | sha256 -c - >/dev/null
  mkdir "$work/$3"
  tar -xf "$work/archive" -C "$work/$3" --strip-components=1
}

if [[ ! $windows ]] && ! command -v ninja >/dev/null; then
  printf 'Install ninja first, for example with: brew install ninja\n' >&2
  exit 1
fi
printf 'Building FFmpeg %s and dav1d %s (a few minutes, once)\n' "$ffmpeg" "$dav1d"
fetch "https://ffmpeg.org/releases/ffmpeg-$ffmpeg.tar.xz" "$ffmpeg_sha" ffmpeg
fetch "https://downloads.videolan.org/pub/videolan/dav1d/$dav1d/dav1d-$dav1d.tar.xz" "$dav1d_sha" dav1d
"$python" -m venv "$work/venv"
printf 'meson==%s --hash=sha256:%s\n' "$meson" "$meson_sha" > "$work/requirements"
if [[ $windows ]]; then
  printf 'ninja==%s --hash=sha256:%s\n' "$ninja" "$ninja_sha" >> "$work/requirements"
  export PATH="$tools:$PATH"
fi
"$tools/pip" install -q --isolated --disable-pip-version-check \
  --index-url https://pypi.org/simple --require-hashes -r "$work/requirements"

# FFmpeg finds dav1d only through pkg-config. This stands in for it, so the
# build needs no extra tool and cannot pick up Homebrew libraries.
cat > "$work/pkg-config" <<SH
#!/bin/bash
case "\$*" in
  *--version*) echo 0.29 ;;
  *dav1d*--cflags*|*--cflags*dav1d*) echo "-I$prefix/include" ;;
  *dav1d*--libs*|*--libs*dav1d*) echo "-L$prefix/lib -ldav1d" ;;
  *dav1d*) exit 0 ;;
  *) exit 1 ;;
esac
SH
chmod +x "$work/pkg-config"

"$tools/meson" setup "$work/dav1d/build" "$work/dav1d" --prefix "$prefix" \
  --libdir lib --buildtype release --default-library static -Db_vscrt=mt \
  -Denable_tools=false -Denable_tests=false -Dlogging=false > "$work/log" ||
  { cat "$work/log" >&2; exit 1; }
ninja -C "$work/dav1d/build" install > "$work/log" || { cat "$work/log" >&2; exit 1; }

if [[ $windows ]]; then
  mv "$prefix/lib/libdav1d.a" "$prefix/lib/dav1d.lib"
  # macOS includes zlib. Matroska and QuickTime files can use it for headers.
  fetch "https://github.com/madler/zlib/releases/download/v$zlib/zlib-$zlib.tar.xz" "$zlib_sha" zlib
  (cd "$work/zlib" && cl -nologo -c -O2 -MT ./*.c && lib -nologo "-out:$prefix/lib/z.lib" ./*.obj &&
    cp zlib.h zconf.h "$prefix/include/") > "$work/log" || { cat "$work/log" >&2; exit 1; }
  platform=(--toolchain=msvc --target-os=win64 --arch=x86_64
    --extra-cflags="-MT -I$prefix/include" --extra-ldflags="-libpath:$prefix/lib"
    --enable-d3d11va
    --enable-hwaccel=h264_d3d11va2,hevc_d3d11va2,vp9_d3d11va2,mpeg2_d3d11va2)
else
  platform=(--cc="$CC" --ar="$AR" --nm="$NM" --ranlib="$RANLIB" --strip="$STRIP" --enable-pic
    --enable-videotoolbox
    --enable-hwaccel=h264_videotoolbox,hevc_videotoolbox,vp9_videotoolbox,mpeg2_videotoolbox,mpeg4_videotoolbox)
fi

# Only local playback is enabled: no file, playlist, or remote protocols that a
# crafted torrent could use to reach other data. GPL and nonfree code stay off.
video=h264,hevc,libdav1d,vp8,vp9,mpeg1video,mpeg2video,mpeg4,msmpeg4v1,msmpeg4v2,msmpeg4v3,wmv1,wmv2,wmv3,vc1,theora
audio=aac,aac_latm,ac3,eac3,dca,truehd,mlp,mp1float,mp2float,mp3float,flac,alac,opus,vorbis,wmav1,wmav2,wmapro,wmalossless
pcm=pcm_u8,pcm_s16le,pcm_s16be,pcm_s24le,pcm_s24be,pcm_s32le,pcm_f32le,pcm_bluray,pcm_dvd
(
  cd "$work/ffmpeg" &&
  ./configure --prefix="$prefix" "${platform[@]}" --pkg-config="$work/pkg-config" \
    --enable-static --disable-shared --disable-debug \
    --disable-autodetect --disable-everything --disable-programs --disable-doc \
    --disable-avdevice --disable-avfilter --enable-network \
    --enable-libdav1d --enable-zlib \
    --enable-protocol=http,tcp \
    --enable-demuxer=matroska,mov,avi,asf,mpegts,mpegps,mpegvideo \
    --enable-decoder="$video,$audio,$pcm" \
    --enable-parser=h264,hevc,av1,vp8,vp9,mpegvideo,mpeg4video,vc1,aac,aac_latm,ac3,dca,mlp,mpegaudio,flac,opus,vorbis &&
    make -j"$jobs" install
) > "$work/log" 2>&1 || {
  tail -n 60 "$work/ffmpeg/ffbuild/config.log" >&2 || true
  grep -iE -A 3 'error|fatal' "$work/log" | head -n 60 >&2 || true
  tail -n 60 "$work/log" >&2
  exit 1
}
if [[ $windows ]]; then
  # Rust looks for static libraries under their Windows names.
  for name in avcodec avformat avutil swresample swscale; do
    mv "$prefix/lib/lib$name.a" "$prefix/lib/$name.lib"
  done
fi

# Licenses ship with the app, as the LGPL and BSD terms require.
mkdir "$prefix/licenses"
cp "$work/ffmpeg/COPYING.LGPLv2.1" "$prefix/licenses/FFmpeg-LGPL-2.1.txt"
cp "$work/dav1d/COPYING" "$prefix/licenses/dav1d-BSD-2-Clause.txt"
if [[ $windows ]]; then cp "$work/zlib/LICENSE" "$prefix/licenses/zlib.txt"; fi
printf '%s' "$recipe" > "$prefix/recipe"
rm -rf "$root"
mkdir -p "$(dirname "$root")"
mv "$prefix" "$root"
printf 'Built: %s\n' "$root"
