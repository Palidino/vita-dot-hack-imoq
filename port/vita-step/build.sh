#!/bin/sh
# Build .hack//IMOQ (Infection, Mutation, Outbreak, Quarantine) for the Vita:
# vita-step (piney_apples's crates/vita-step, the game's Session drawn by
# vitaGL) as port/vita-step/build/dothack-imoq.vpk.
#
#   sh port/vita-step/build.sh            build the VPK
#   sh port/vita-step/build.sh --probe    also run the PC check first (needs
#                                         disc/infection.iso)
#
# The VPK holds nothing of the games': copy your disc images (any .iso
# names) to ux0:data/dothack/; a game's first start makes its port data.
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../.." && pwd)
src="$root/piney_apples"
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

# ring (rustls's crypto, for the cross saves' HTTPS) builds its ARM assembly
# only for the systems it lists: Linux's ABI and the Switch's "horizon". The
# Vita's ABI is the same (ELF, EABI hard-float), so the Vita builds a copy of
# the registry's ring with "vita" added there; other builds use ring as it is.
ring_version=$(sed -n '/^name = "ring"$/{n;s/^version = "\(.*\)"$/\1/p;}' "$src/Cargo.lock")
ring_src=$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/"ring-$ring_version" 2>/dev/null | head -1)
if [ -z "$ring_src" ]; then
    (cd "$src" && cargo fetch -q)
    ring_src=$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/"ring-$ring_version" | head -1)
fi
ring_vita="$src/target/ring-vita/ring-$ring_version"
if [ ! -f "$ring_vita/.vita" ]; then
    rm -rf "$ring_vita"
    mkdir -p "$(dirname "$ring_vita")"
    cp -R "$ring_src" "$ring_vita"
    sed -i '' 's/oss: &\["horizon"\],/oss: \&["horizon", "vita"],/' "$ring_vita/build.rs"
    grep -q '"horizon", "vita"' "$ring_vita/build.rs" || { echo "ring: could not add vita"; exit 1; }
    touch "$ring_vita/.vita"
fi

echo "== vita-step for $target"
# The patch takes ring out of the registry in Cargo.lock: put the lock back.
cp "$src/Cargo.lock" "$out/Cargo.lock.keep"
(cd "$src" && cargo +nightly build -Z build-std=std,panic_abort --target "$target" --release -p vita-step \
    --config "patch.crates-io.ring.path=\"$ring_vita\"") || { cp "$out/Cargo.lock.keep" "$src/Cargo.lock"; exit 1; }
cp "$out/Cargo.lock.keep" "$src/Cargo.lock"

elf="$out/vita-step.elf"
cp "$src/target/$target/release/vita-step.elf" "$elf"
python3 "$here/use-ur0-shacc.py" "$elf"
vita-elf-create "$elf" "$out/vita-step.velf"
vita-make-fself -c "$out/vita-step.velf" "$out/eboot.bin"
vita-mksfoex -s APP_VER="$version" -s VERSION="$version" -s TITLE_ID=DHACK0003 -d PARENTAL_LEVEL=1 \
    ".hack//IMOQ" "$out/param.sfo"
# The splash vita-step shows from vitaGL's start until the game's first
# frame: sce_sys/pic0.png as raw 960 x 544 RGB (app0:splash.rgb).
ffmpeg -v error -y -i "$here/sce_sys/pic0.png" -f rawvideo -pix_fmt rgb24 "$out/splash.rgb"
# The LiveArea: sce_sys holds 8-bit indexed PNGs (the Vita's format), made
# from art/ (the originals).
sce="$here/sce_sys"
rm -f "$out/dothack-imoq.vpk"
vita-pack-vpk -s "$out/param.sfo" -b "$out/eboot.bin" \
    -a "$sce/icon0.png=sce_sys/icon0.png" \
    -a "$sce/pic0.png=sce_sys/pic0.png" \
    -a "$sce/livearea/contents/bg.png=sce_sys/livearea/contents/bg.png" \
    -a "$sce/livearea/contents/startup.png=sce_sys/livearea/contents/startup.png" \
    -a "$sce/livearea/contents/template.xml=sce_sys/livearea/contents/template.xml" \
    -a "$out/splash.rgb=splash.rgb" \
    "$out/dothack-imoq.vpk"

ls -l "$out/dothack-imoq.vpk"
echo "On the Vita: install $out/dothack-imoq.vpk, and copy"
echo "  your disc images to ux0:data/dothack/ (once; Infection's is needed)."
echo "A game's first start makes its port data in ux0:data/dothack/piney."
