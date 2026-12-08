#!/usr/bin/env python3
"""Build an ISO 9660 image holding only some files of a disc.

    subset_iso.py SOURCE.iso DEST.iso PATH [PATH ...]

Each PATH is a file on SOURCE (``DATA/DESKTOP.PRG``) or a whole directory
(``DATA/``). The files keep their paths, one directory level deep as on the
.hack discs. It is for checking a part of the game where the whole 2.6 GB
disc cannot go, for instance a headless run of piney-game on another
machine. tools/mini_iso.py stays as the Vita stepper's fixed four-file image.
"""

import struct
import sys
from pathlib import Path

from mini_iso import SECTOR, both_endian_u16, both_endian_u32, dir_record, pad_dir, read_dir


def tree(image):
    """Every file on the disc: {"DIR/NAME": (lba, size)}."""
    image.seek(16 * SECTOR)
    pvd = image.read(SECTOR)
    root = pvd[156:]
    out = {}

    def walk(lba, size, prefix):
        for name, extent, length, is_dir in read_dir(image, lba, size):
            if is_dir:
                walk(extent, length, prefix + name + "/")
            else:
                out[prefix + name] = (extent, length)

    walk(struct.unpack_from("<I", root, 2)[0], struct.unpack_from("<I", root, 10)[0], "")
    return out


def build(source, dest, wanted):
    with source.open("rb") as image:
        files = tree(image)
        chosen = {}
        for w in wanted:
            hits = [p for p in files if p == w or (w.endswith("/") and p.startswith(w))]
            if not hits:
                sys.exit(f"{w}: not on {source}")
            for p in hits:
                chosen[p] = files[p]
        dirs = sorted({p.split("/")[0] for p in chosen if "/" in p})
        roots = sorted(p for p in chosen if "/" not in p)
        # Layout: 16 PVD, 17 terminator, 18 root, then one sector per
        # directory, then the files in the order given.
        root_lba = 18
        dir_lba = {d: 19 + i for i, d in enumerate(dirs)}
        cursor = 19 + len(dirs)
        extents = {}
        order = sorted(chosen)
        for p in order:
            extents[p] = cursor
            cursor += (chosen[p][1] + SECTOR - 1) // SECTOR
        root_records = [dir_record(b"\x00", root_lba, SECTOR, True), dir_record(b"\x01", root_lba, SECTOR, True)]
        for name in sorted(dirs + roots):
            if name in dir_lba:
                root_records.append(dir_record(name, dir_lba[name], SECTOR, True))
            else:
                root_records.append(dir_record(name, extents[name], chosen[name][1], False))
        root_blob = pad_dir(root_records)
        if len(root_blob) > SECTOR:
            sys.exit("root directory over one sector")
        dir_blobs = []
        for d in dirs:
            records = [dir_record(b"\x00", dir_lba[d], SECTOR, True), dir_record(b"\x01", root_lba, SECTOR, True)]
            for p in order:
                if p.startswith(d + "/"):
                    records.append(dir_record(p.split("/", 1)[1], extents[p], chosen[p][1], False))
            blob = pad_dir(records)
            if len(blob) > SECTOR:
                sys.exit(f"{d}/ over one sector")
            dir_blobs.append(blob)
        volume = bytearray(SECTOR)
        volume[0] = 1
        volume[1:6] = b"CD001"
        volume[6] = 1
        volume[8:40] = b"PLAYSTATION".ljust(32)
        volume[40:72] = b"INFECTION".ljust(32)
        volume[80:88] = both_endian_u32(cursor)
        volume[120:124] = both_endian_u16(1)
        volume[124:128] = both_endian_u16(1)
        volume[128:132] = both_endian_u16(SECTOR)
        volume[132:140] = both_endian_u32(SECTOR)
        volume[156 : 156 + 34] = root_records[0]
        volume[156 + 10 : 156 + 18] = both_endian_u32(len(root_blob))
        end = bytearray(SECTOR)
        end[0] = 255
        end[1:6] = b"CD001"
        end[6] = 1
        dest.parent.mkdir(parents=True, exist_ok=True)
        with dest.open("wb") as out:
            out.write(b"\x00" * 16 * SECTOR)
            out.write(volume)
            out.write(end)
            out.write(root_blob)
            for blob in dir_blobs:
                out.write(blob)
            for p in order:
                lba, size = chosen[p]
                image.seek(lba * SECTOR)
                left = size
                while left:
                    chunk = image.read(min(left, 1 << 24))
                    out.write(chunk)
                    left -= len(chunk)
                extra = (-size) % SECTOR
                if extra:
                    out.write(b"\x00" * extra)
    print(f"wrote {dest} {dest.stat().st_size} bytes, {len(order)} files")


def main():
    if len(sys.argv) < 4:
        sys.exit(__doc__)
    build(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3:])


if __name__ == "__main__":
    main()
