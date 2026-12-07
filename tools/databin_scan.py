#!/usr/bin/env python3
"""Count the gzip members in DATA/DATA.BIN without writing them out."""

import argparse
import struct
import sys
from pathlib import Path

SECTOR = 2048
GZIP = b"\x1f\x8b\x08"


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
        name = blob[offset + 33 : offset + 33 + name_len].split(b";", 1)[0]
        extent = struct.unpack_from("<I", blob, offset + 2)[0]
        file_size = struct.unpack_from("<I", blob, offset + 10)[0]
        flags = blob[offset + 25]
        if name not in (b"\x00", b"\x01"):
            entries.append((name, extent, file_size, bool(flags & 2)))
        offset += length
    return entries


def find_file(image, entries, parts):
    wanted = parts[0].encode("ascii")
    match = next((item for item in entries if item[0] == wanted), None)
    if match is None:
        sys.exit(f"missing {parts[0]}")
    name, lba, size, is_dir = match
    if len(parts) == 1:
        if is_dir:
            sys.exit(f"{name.decode()} is a directory")
        return lba, size
    if not is_dir:
        sys.exit(f"{parts[0]} is not a directory")
    return find_file(image, read_dir(image, lba, size), parts[1:])


def member_name(header):
    if len(header) < 10 or not (header[3] & 0x08):
        return None
    end = header.find(b"\x00", 10)
    if end < 0:
        return None
    return header[10:end].decode("ascii", "replace")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("iso", type=Path)
    parser.add_argument("--names", action="store_true", help="print each gzip member name")
    args = parser.parse_args()
    with args.iso.open("rb") as image:
        image.seek(16 * SECTOR)
        pvd = image.read(SECTOR)
        if pvd[0] != 1 or pvd[1:6] != b"CD001":
            sys.exit("not an ISO 9660 primary volume")
        root = pvd[156:]
        root_lba = struct.unpack_from("<I", root, 2)[0]
        root_size = struct.unpack_from("<I", root, 10)[0]
        lba, size = find_file(image, read_dir(image, root_lba, root_size), ["DATA", "DATA.BIN"])
        count = 0
        image.seek(lba * SECTOR)
        left = size
        while left >= 10:
            header = image.read(min(SECTOR, left))
            if len(header) < 10:
                break
            if header[:3] == GZIP:
                count += 1
                if args.names:
                    print(member_name(header) or "")
            left -= len(header)
    print(f"DATA.BIN bytes {size}")
    print(f"gzip members {count}")


if __name__ == "__main__":
    main()
