#!/bin/sh
# Builds the pictures of the readme. Run it in the root of the repository, in Git Bash, after `cargo build --release`.
# It needs Python with `numpy scipy pillow moderngl`, ffmpeg and a graphics card, but not the music of the film.
set -e
sleek=${SLEEK:-./target/release/sleek.exe}
python=${PYTHON:-python}
mkdir -p film/art film/layers film/out/views

"$python" film/src/art.py
"$python" film/src/icon.py film/art/icon.ico film/art/icon.png
"$python" film/src/walls.py

# The pictures
views=film/out/views
"$python" -c "
from PIL import Image
for name, c in (('black', 0), ('white', 255)): Image.new('RGB', (1920, 1080), (c,) * 3).save('$views/' + name + '.png')"
# Over black and over white at the same moment, as the music and the clock go on.
paint() {
    out=$1
    view=$2
    shift 2
    "$sleek" --render "$view" "$views/$out-black.png" "wall=$views/black.png" "$@" &
    "$sleek" --render "$view" "$views/$out-white.png" "wall=$views/white.png" "$@"
    wait $!
}
top='set=bar.edge="top"'
paint dark-music bar accent=#ffb443 "$top" open=pill-music
# The large Start has room for all of the apps.
large='set=search.start_size="large"'
for panel in quick home start; do paint "dark-$panel" bar accent=#ffb443 "$top" "$large" "open=$panel"; done
for panel in weather home start; do paint "light-$panel" bar light accent=#d9486f "$large" "open=$panel"; done
paint pointer settings-pointer accent=#8b7bff set=pointer.on=true set=pointer.motion=\"glide\"
"$sleek" --render pointers "$views/pointers" scale=3 accent=#8b7bff
for view in clips shot pill-shot; do paint "$view" "$view" accent=#ffb443; done
"$python" film/src/scenes.py "$views" docs/images

# The loop
root="$(pwd -W)/film"
layers() {
    name=$1
    shift
    "$sleek" --render layers "$root/layers/$name" "cover=$root/art/cover.png" "face=$root/art/face.png" "icon=$root/art/notes.png" "$@"
}
volume=$(for i in $(seq 30 3 72); do printf 'pill-volume:0.%d ' "$i"; done)
layers violet accent=#8b7bff scale=4 bar
layers pill accent=#8b7bff scale=4 pill-music
layers coral accent=#ff7d5c scale=4 bar
layers mint accent=#2fd0b0 scale=4 bar
layers light light accent=#d9486f scale=4 bar
layers banner-amber accent=#ffb443 scale=8 bar pill-music pill-toast $volume
layers banner-rose accent=#ee5c93 scale=8 bar pill-music pill-toast $volume
layers banner-mint accent=#2fd0b0 scale=8 bar pill-music pill-toast $volume
"$python" film/src/banner.py film/out/banner.mp4
ffmpeg -y -v error -i film/out/banner.mp4 -vf "fps=30,scale=1280:360:flags=lanczos" \
    -c:v libwebp_anim -quality 90 -compression_level 5 -preset picture -loop 0 docs/images/banner.webp
