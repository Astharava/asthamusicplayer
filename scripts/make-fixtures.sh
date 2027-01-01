#!/usr/bin/env sh
# Regenerates the small audio files used by the Rust tests. Needs ffmpeg.
# They are synthetic tones made for this project, so they carry no third-party rights.
set -eu
out="$(dirname "$0")/../src-tauri/tests/fixtures"
gen() { # rate seconds channels output extra...
  rate=$1; secs=$2; ch=$3; file=$4; shift 4
  ffmpeg -hide_banner -loglevel error -y -f lavfi -i "sine=frequency=440:sample_rate=$rate:duration=$secs" \
    -ac "$ch" \
    -metadata title='残酷な天使のテーゼ ﾃｽﾄ' -metadata artist='宇多田ヒカル' -metadata album='初恋' \
    -metadata album_artist='宇多田ヒカル' -metadata genre='J-Pop' -metadata date='2018' \
    -metadata track='3' -metadata disc='1' \
    -fflags +bitexact -flags:a +bitexact "$@" "$out/$file"
}
gen 44100 1 2 tone.wav -c:a pcm_s16le
gen 44100 1 2 tone.flac -c:a flac
gen 44100 1 2 tone.mp3 -c:a libmp3lame -b:a 96k
gen 44100 1 2 tone.ogg -c:a libvorbis -b:a 96k
gen 44100 1 2 tone.aac -c:a aac -b:a 96k -f adts
gen 44100 1 2 tone.m4a -c:a aac -b:a 96k
gen 22050 1 1 mono-22k.wav -c:a pcm_s16le
gen 8000 5 1 long.wav -c:a pcm_s16le
# No tags at all, to exercise the file-name fallback.
ffmpeg -hide_banner -loglevel error -y -f lavfi -i "sine=frequency=440:sample_rate=22050:duration=0.2" \
  -ac 1 -map_metadata -1 -fflags +bitexact -c:a pcm_s16le "$out/untagged.wav"
