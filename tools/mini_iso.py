#!/usr/bin/env python3
"""Build a small ISO 9660 image with the files the Vita stepper reads.

The full disc stays where it is. This image has SYSTEM.CNF, DATA/DEMO.PRG,
DATA/GCMN.PRG and DATA/DATA.BIN so the Vita title can read the demo overlay
and the archive without the rest of the 2.4 GB disc.
"""

import argparse
import struct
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
        name = blob[offset + 33 : offset + 33 + name_len].split(b";", 1)[0].decode("ascii", "replace")
        extent = struct.unpack_from("<I", blob, offset + 2)[0]
        file_size = struct.unpack_from("<I", blob, offset + 10)[0]
        flags = blob[offset + 25]
        if name not in ("\x00", "\x01"):
            entries.append((name, extent, file_size, bool(flags & 2)))
        offset += length
    return entries


def take(image, root, parts):
    entries = root
    for index, part in enumerate(parts):
        match = next(item for item in entries if item[0] == part)
        if index == len(parts) - 1:
            image.seek(match[1] * SECTOR)
            return image.read(match[2])
        entries = read_dir(image, match[1], match[2])
    raise RuntimeError(parts)


def both_endian_u32(value):
    return struct.pack("<I", value) + struct.pack(">I", value)


def both_endian_u16(value):
    return struct.pack("<H", value) + struct.pack(">H", value)


def dir_record(name, lba, size, is_dir):
    ident = name if isinstance(name, bytes) else name.encode("ascii") + b";1"
    record = bytearray(33 + len(ident))
    record[0] = len(record)
    record[2:10] = both_endian_u32(lba)
    record[10:18] = both_endian_u32(size)
    record[25] = 2 if is_dir else 0
    record[28] = 1
    record[31] = 1
    record[32] = len(ident)
    record[33:] = ident
    return bytes(record)


def pad_dir(records):
    blob = b"".join(records)
    if len(blob) % SECTOR:
        blob += b"\x00" * (SECTOR - len(blob) % SECTOR)
    return blob


def build(source, dest):
    with source.open("rb") as image:
        image.seek(16 * SECTOR)
        pvd = image.read(SECTOR)
        root = pvd[156:]
        root_lba = struct.unpack_from("<I", root, 2)[0]
        root_size = struct.unpack_from("<I", root, 10)[0]
        entries = read_dir(image, root_lba, root_size)
        cnf = take(image, entries, ["SYSTEM.CNF"])
        demo = take(image, entries, ["DATA", "DEMO.PRG"])
        gcmn = take(image, entries, ["DATA", "GCMN.PRG"])
        data_bin = take(image, entries, ["DATA", "DATA.BIN"])
    files = {
        "SYSTEM.CNF": cnf,
        "DATA/DEMO.PRG": demo,
        "DATA/GCMN.PRG": gcmn,
        "DATA/DATA.BIN": data_bin,
    }
    # Layout: 0-15 empty, 16 PVD, 17 terminator, 18 root, 19 DATA dir, then files.
    root_lba = 18
    data_lba = 19
    cursor = 20
    extents = {}
    for name, payload in files.items():
        extents[name] = cursor
        cursor += (len(payload) + SECTOR - 1) // SECTOR
    root_dot = dir_record(b"\x00", root_lba, SECTOR, True)
    root_dotdot = dir_record(b"\x01", root_lba, SECTOR, True)
    data_record = dir_record("DATA", data_lba, SECTOR, True)
    cnf_record = dir_record("SYSTEM.CNF", extents["SYSTEM.CNF"], len(files["SYSTEM.CNF"]), False)
    root_blob = pad_dir([root_dot, root_dotdot, data_record, cnf_record])
    data_dot = dir_record(b"\x00", data_lba, SECTOR, True)
    data_dotdot = dir_record(b"\x01", root_lba, SECTOR, True)
    demo_record = dir_record("DEMO.PRG", extents["DATA/DEMO.PRG"], len(files["DATA/DEMO.PRG"]), False)
    gcmn_record = dir_record("GCMN.PRG", extents["DATA/GCMN.PRG"], len(files["DATA/GCMN.PRG"]), False)
    bin_record = dir_record("DATA.BIN", extents["DATA/DATA.BIN"], len(files["DATA/DATA.BIN"]), False)
    data_blob = pad_dir([data_dot, data_dotdot, demo_record, gcmn_record, bin_record])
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
    volume[156:156 + len(root_dot)] = root_dot
    volume[156 + 2 : 156 + 10] = both_endian_u32(root_lba)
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
        # sectors 18 and 19
        out.write(root_blob[:SECTOR])
        out.write(data_blob[:SECTOR])
        for name, payload in files.items():
            out.write(payload)
            extra = (-len(payload)) % SECTOR
            if extra:
                out.write(b"\x00" * extra)
    print(f"wrote {dest} {dest.stat().st_size} bytes, next sector {cursor}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("dest", type=Path)
    args = parser.parse_args()
    build(args.source, args.dest)


if __name__ == "__main__":
    main()
