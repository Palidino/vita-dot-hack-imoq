#!/usr/bin/env python3
"""Pull one CCSF texture out of DATA/DATA.BIN the way piney-data does.

The archive walk matches piney-data's archive.rs (sector-aligned gzip, FNAME).
The scene walk and PSMT4/PSMT8 palette expand match ccs.rs and texture.rs.
Nothing is written except the one RGBA image this command is asked for.
"""

import argparse
import gzip
import struct
import sys
from pathlib import Path

SECTOR = 2048
PSMT8 = 0x13
PSMT4 = 0x14
HEADER = 0x0001
INDEX = 0x0002
FRAME = 0x0005
TEXTURE = 0x0300
CLUT = 0x0400
SETUP_KINDS = {
    0x0003, 0x0005, 0x0100, 0x0200, 0x0300, 0x0400, 0x0500, 0x0600, 0x0700,
    0x0800, 0x0900, 0x0A00, 0x0B00, 0x0C00, 0x0D00, 0x0E00, 0x1000, 0x1100,
    0x1200, 0x1300, 0x1400, 0x1700, 0x1800, 0x1900, 0x2000, 0x2200,
}
FRAME_KINDS = {
    0xFF01, 0x0005, 0x0101, 0x0108, 0x0201, 0x0502, 0x0601, 0x0602, 0x0604,
    0x0606, 0x0608, 0x0802, 0x0803, 0x1801, 0x1901, 0x2201,
}


def u8(data, offset):
    return data[offset]


def u16(data, offset):
    return struct.unpack_from("<H", data, offset)[0]


def u32(data, offset):
    return struct.unpack_from("<I", data, offset)[0]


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
        extent = u32(blob, offset + 2)
        file_size = u32(blob, offset + 10)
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
    _name, lba, size, is_dir = match
    if len(parts) == 1:
        return lba, size
    return find_file(image, read_dir(image, lba, size), parts[1:])


def members(blob):
    starts = [offset for offset in range(0, len(blob) - 2, SECTOR) if blob[offset : offset + 3] == b"\x1f\x8b\x08"]
    found = []
    for index, offset in enumerate(starts):
        end = starts[index + 1] if index + 1 < len(starts) else len(blob)
        flags = blob[offset + 3]
        cursor = offset + 10
        if flags & 4:
            cursor += 2 + u16(blob, cursor)
        name = ""
        if flags & 8:
            nul = blob.find(b"\x00", cursor, end)
            name = blob[cursor : nul if nul >= 0 else end].decode("ascii", "replace")
        found.append((name, offset, end - offset))
    return found


def inflate(blob, offset, length):
    return gzip.GzipFile(fileobj=__import__("io").BytesIO(blob[offset : offset + length])).read()


def texture_end(data, position, version):
    cursor = position + 8 + (12 if version >= 0x92 else 8)
    mipmaps = 0
    if version >= 0x90:
        mipmaps = u8(data, cursor + 2)
        cursor += 8
    else:
        cursor += 4
    for _ in range(mipmaps + 1):
        count = u32(data, cursor + 4)
        cursor += 8 + 4 * count
    return cursor


def walk(data, version):
    chunks = []
    position = 0
    in_frames = False
    while position + 8 <= len(data):
        word = u32(data, position)
        size = u32(data, position + 4)
        kind = word & 0xFFFF
        tag = word >> 16
        known = kind in FRAME_KINDS if in_frames else kind in (HEADER, INDEX) or kind in SETUP_KINDS
        if tag not in (0xCCCC, 0) or not known:
            break
        if in_frames:
            end = position + 8 + 4 * size
        elif kind == TEXTURE:
            end = texture_end(data, position, version)
        else:
            end = position + 8 + 4 * size
        if end > len(data):
            break
        chunks.append((kind, position, end, in_frames))
        if kind == FRAME and not in_frames:
            in_frames = True
        position = end
    return chunks


def parse_ccs(data):
    if u32(data, 0) != 0xCCCC0001 or data[8:12] != b"CCSF":
        raise ValueError("not a CCSF file")
    version = u16(data, 44)
    count = u32(data, 52)
    index = 56 + 4 * count
    if u32(data, index) != 0xCCCC0002:
        raise ValueError("missing name table")
    return version, walk(data, version)


def textures_of(data):
    version, chunks = parse_ccs(data)
    cluts = {}
    textures = []
    for kind, offset, _end, in_frames in chunks:
        if in_frames:
            continue
        cursor = offset + 8
        if kind == CLUT:
            object_id = u32(data, cursor)
            cursor += 8 if version >= 0x92 else 4
            count = u32(data, cursor + 8)
            cursor += 12
            colours = [data[cursor + 4 * i : cursor + 4 * i + 4] for i in range(count)]
            cluts[object_id] = colours
        elif kind == TEXTURE and version >= 0x90:
            object_id = u32(data, cursor)
            clut = u32(data, cursor + 4)
            cursor += 12 if version >= 0x92 else 8
            flag, psm, mipmap, _aref, tw, th = data[cursor : cursor + 6]
            cursor += 8
            levels = []
            for _level in range(mipmap + 1):
                count = u32(data, cursor + 4)
                pixels = data[cursor + 8 : cursor + 8 + 4 * count]
                levels.append(pixels)
                cursor += 8 + 4 * count
            textures.append((object_id, clut, psm, tw, th, levels))
    return cluts, textures


def to_rgba(psm, tw, th, pixels, colours):
    width = 1 << tw
    height = 1 << th
    palette = []
    for colour in colours:
        red, green, blue, alpha = colour
        palette.append((red, green, blue, min(255, alpha * 2)))
    out = bytearray(width * height * 4)
    missing = bytes((255, 0, 255, 255))

    def paint(index, pixel):
        colour = palette[pixel] if pixel < len(palette) else missing
        out[index * 4 : index * 4 + 4] = bytes(colour)

    if psm == PSMT8:
        for index in range(width * height):
            paint(index, pixels[index])
    elif psm == PSMT4:
        for index in range(width * height):
            byte = pixels[index >> 1]
            paint(index, (byte >> 4) if index & 1 else (byte & 15))
    else:
        raise ValueError(f"psm 0x{psm:02x} not handled")
    stride = width * 4
    rows = [out[y * stride : (y + 1) * stride] for y in range(height)]
    flipped = bytearray()
    for row in reversed(rows):
        flipped.extend(row)
    return width, height, flipped


def object_names(scene):
    count = u32(scene, 52)
    index = 56 + 4 * count
    file_count = u32(scene, index + 8)
    object_count = u32(scene, index + 12)
    base = index + 16
    names = []
    for index_object in range(object_count):
        raw = scene[base + 32 * (file_count + index_object) : base + 32 * (file_count + index_object) + 30]
        names.append(raw.split(b"\x00", 1)[0].decode("ascii", "replace"))
    return names


def place_on_frame(rgba, width, height, frame_w, frame_h):
    """Center the texture in a black GS buffer. Alpha composites over black."""
    frame = bytearray(frame_w * frame_h * 4)
    origin_x = max(0, (frame_w - width) // 2)
    origin_y = max(0, (frame_h - height) // 2)
    copy_w = min(width, frame_w)
    copy_h = min(height, frame_h)
    for y in range(copy_h):
        for x in range(copy_w):
            src = (y * width + x) * 4
            red, green, blue, alpha = rgba[src : src + 4]
            scale = alpha / 255
            dst = ((origin_y + y) * frame_w + origin_x + x) * 4
            frame[dst] = int(red * scale)
            frame[dst + 1] = int(green * scale)
            frame[dst + 2] = int(blue * scale)
            frame[dst + 3] = 255
    return frame_w, frame_h, frame


def load_archive(iso):
    with iso.open("rb") as image:
        image.seek(16 * SECTOR)
        pvd = image.read(SECTOR)
        root = pvd[156:]
        lba, size = find_file(
            image,
            read_dir(image, u32(root, 2), u32(root, 10)),
            ["DATA", "DATA.BIN"],
        )
        image.seek(lba * SECTOR)
        return image.read(size)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("iso", type=Path)
    parser.add_argument("--member", default="title1.cmp")
    parser.add_argument("--texture", help="TEX_ object name; default is the file's first texture")
    parser.add_argument("--frame", help="WxH GS buffer to place the texture in, centered")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--c", type=Path, help="write a C translation unit instead of a raw image")
    parser.add_argument("--list", action="store_true")
    args = parser.parse_args()
    archive = load_archive(args.iso)
    found = next((item for item in members(archive) if item[0].lower() == args.member.lower()), None)
    if found is None:
        sys.exit(f"{args.member} is not in DATA.BIN")
    name, offset, length = found
    scene = inflate(archive, offset, length)
    cluts, textures = textures_of(scene)
    if args.list or (args.out is None and args.c is None):
        print(f"{name} version scene bytes {len(scene)} textures {len(textures)}")
        for object_id, clut, psm, tw, th, _levels in textures:
            print(f"  object {object_id} clut {clut} psm 0x{psm:02x} {1 << tw}x{1 << th}")
        return
    if not textures:
        sys.exit(f"{name} has no texture")
    chosen = textures[0]
    if args.texture:
        names = object_names(scene)
        chosen = next((item for item in textures if names[item[0]] == args.texture), None)
        if chosen is None:
            sys.exit(f"{name} has no {args.texture}")
    object_id, clut, psm, tw, th, levels = chosen
    if clut not in cluts:
        sys.exit(f"{name} texture {object_id} has no palette {clut}")
    width, height, rgba = to_rgba(psm, tw, th, levels[0], cluts[clut])
    if args.frame:
        frame_w, frame_h = (int(part) for part in args.frame.lower().split("x"))
        width, height, rgba = place_on_frame(rgba, width, height, frame_w, frame_h)
    if args.c is not None:
        args.c.parent.mkdir(parents=True, exist_ok=True)
        lines = [
            "#include <stdint.h>",
            f"const uint32_t game_tex_w = {width};",
            f"const uint32_t game_tex_h = {height};",
            f"const uint8_t game_tex_rgba[{len(rgba)}] = {{",
        ]
        for offset in range(0, len(rgba), 16):
            chunk = ", ".join(str(byte) for byte in rgba[offset : offset + 16])
            lines.append(f"  {chunk},")
        lines.append("};")
        args.c.write_text("\n".join(lines) + "\n")
        print(f"wrote {args.c} {width}x{height} from {name} object {object_id}")
        return
    if args.out is None:
        sys.exit("pass --out or --c")
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_bytes(struct.pack("<II", width, height) + rgba)
    print(f"wrote {args.out} {width}x{height} from {name} object {object_id}")


if __name__ == "__main__":
    main()
