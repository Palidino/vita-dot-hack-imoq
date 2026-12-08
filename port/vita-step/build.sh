#!/bin/sh
# Build .hack//Infection for the Vita: vita-step (piney_apples's crates/vita-step,
# the game's Session drawn by vitaGL) as port/vita-step/build/infection-step.vpk,
# and the files that go beside it on the memory card in
# port/vita-step/build/ux0/data/dothack/.
#
#   sh port/vita-step/build.sh            build the VPK and the card folder
#   sh port/vita-step/build.sh --probe    also run the PC check first
#
# The card folder holds the port data (piney/), not the disc: copy
# disc/infection.iso to ux0:data/dothack/infection.iso once yourself.
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../.." && pwd)
src="$root/.src/piney_apples"
out="$here/build"
disc="$root/disc/infection.iso"
target=armv7-sony-vita-newlibeabihf
version=00.04

. "$root/env.sh"
mkdir -p "$out"

if [ "${1:-}" = "--probe" ]; then
    # The same Session and renderer on the Mac, headless, through New Game
    # into name entry; PNGs in build/probe/.
    (cd "$src" && PINEY_HOME="$out/piney-home" cargo run --release -p vita-step --example new_game_probe -- \
        "$disc" "$out/probe" 1500 150)
fi

echo "== vita-step for $target"
(cd "$src" && cargo +nightly build -Z build-std=std,panic_abort --target "$target" --release -p vita-step)

elf="$out/vita-step.elf"
cp "$src/target/$target/release/vita-step.elf" "$elf"
python3 "$here/use-ur0-shacc.py" "$elf"
vita-elf-create "$elf" "$out/vita-step.velf"
vita-make-fself -c "$out/vita-step.velf" "$out/eboot.bin"
vita-mksfoex -s APP_VER="$version" -s VERSION="$version" -s TITLE_ID=DHACK0003 -d PARENTAL_LEVEL=1 \
    Infection "$out/param.sfo"
# The splash vita-step shows from vitaGL's start until the game's first
# frame: sce_sys/pic0.png as raw 960 x 544 RGB (app0:splash.rgb).
ffmpeg -v error -y -i "$here/sce_sys/pic0.png" -f rawvideo -pix_fmt rgb24 "$out/splash.rgb"
# The LiveArea: sce_sys holds 8-bit indexed PNGs (the Vita's format), made
# from art/ (the originals).
sce="$here/sce_sys"
rm -f "$out/infection-step.vpk"
vita-pack-vpk -s "$out/param.sfo" -b "$out/eboot.bin" \
    -a "$sce/icon0.png=sce_sys/icon0.png" \
    -a "$sce/pic0.png=sce_sys/pic0.png" \
    -a "$sce/livearea/contents/bg.png=sce_sys/livearea/contents/bg.png" \
    -a "$sce/livearea/contents/startup.png=sce_sys/livearea/contents/startup.png" \
    -a "$sce/livearea/contents/template.xml=sce_sys/livearea/contents/template.xml" \
    -a "$out/splash.rgb=splash.rgb" \
    "$out/infection-step.vpk"

# The port data the game reads beside the disc (its event scripts), made by
# piney-build from the disc as the desktop launcher makes it, in the folder
# PINEY_HOME names on the Vita (ux0:data/dothack/piney). Its name carries the
# disc's file name and size.
size=$(stat -f %z "$disc" 2>/dev/null || stat -c %s "$disc")
data="$out/ux0/data/dothack/piney/data/infection-$(printf '%x' "$size")"
if [ ! -f "$data/EVENTS.EVS" ]; then
    echo "== port data"
    (cd "$src" && PINEY_HOME="$out/ux0/data/dothack/piney" cargo run --release -p vita-step --example port_data -- "$disc")
fi
mkdir -p "$out/ux0/data/dothack/card"

ls -l "$out/infection-step.vpk"
echo "Copy to the Vita (VitaShell, USB mode):"
echo "  $out/infection-step.vpk     anywhere, then install it"
echo "  $out/ux0/data/dothack/       to ux0:data/dothack/ (merge)"
echo "  $disc  to ux0:data/dothack/infection.iso (once)"
