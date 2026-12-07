#!/usr/bin/env python3
"""Identify a PS2 DVD image and list its ISO 9660 directories.

Reads only filesystem metadata and SYSTEM.CNF. It does not extract game data.
"""

import argparse
import struct
import sys
from pathlib import Path

SECTOR = 2048


def read_dir(image, lba, size):
    image.seek(lba * SECTOR)
    blob = image.read(size)
    offset = 0
    entries = []
    while offset + 33 < len(blob):
        length = blob[offset]
        if length == 0:
            offset = (offset + SECTOR) & ~(SECTOR - 1)
            if offset >= len(blob):
                break
            continue
        name_len = blob[offset + 32]
        raw = blob[offset + 33 : offset + 33 + name_len]
        name = raw.split(b";", 1)[0].decode("ascii", "replace")
        extent = struct.unpack_from("<I", blob, offset + 2)[0]
        file_size = struct.unpack_from("<I", blob, offset + 10)[0]
        flags = blob[offset + 25]
        if name not in ("\x00", "\x01"):
            entries.append((name, extent, file_size, bool(flags & 2)))
        offset += length
    return entries


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("iso", type=Path)
    parser.add_argument("--depth", type=int, default=1, help="directory levels to print")
    args = parser.parse_args()
    with args.iso.open("rb") as image:
        image.seek(16 * SECTOR)
        pvd = image.read(SECTOR)
        if pvd[0] != 1 or pvd[1:6] != b"CD001":
            sys.exit("not an ISO 9660 primary volume")
        created = pvd[813:830].decode("ascii", "replace")
        root = pvd[156:]
        root_lba = struct.unpack_from("<I", root, 2)[0]
        root_size = struct.unpack_from("<I", root, 10)[0]
        print(f"file: {args.iso}")
        print(f"bytes: {args.iso.stat().st_size}")
        print(f"volume created: {created}")
        entries = read_dir(image, root_lba, root_size)
        cnf = next((item for item in entries if item[0] == "SYSTEM.CNF"), None)
        if cnf is not None:
            image.seek(cnf[1] * SECTOR)
            text = image.read(cnf[2]).decode("ascii", "replace")
            print("SYSTEM.CNF:")
            print(text.rstrip())
        walk(image, entries, args.depth, 0)


def walk(image, entries, depth, level):
    for name, lba, size, is_dir in entries:
        kind = "dir" if is_dir else "file"
        print(f"{'  ' * level}{name}  {size}  {kind}")
        if is_dir and level + 1 < depth:
            walk(image, read_dir(image, lba, size), depth, level + 1)


if __name__ == "__main__":
    main()
