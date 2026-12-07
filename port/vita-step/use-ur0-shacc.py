#!/usr/bin/env python3
"""Point a linked infection-step ELF at ur0:data/libshacccg.suprx.

This SDK's vitaGL opens ur0:data/external/libshacccg.suprx. The module on
this console is ur0:data/libshacccg.suprx. That path is shorter, so the
ELF string is overwritten in place and the leftover bytes are set to NUL.
The C string ends at the first NUL.
"""

import sys
from pathlib import Path

OLD = b"ur0:data/external/libshacccg.suprx"
NEW = b"ur0:data/libshacccg.suprx"
PADDED = NEW + b"\0" * (len(OLD) - len(NEW))


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit("usage: use-ur0-shacc.py ELF")
    if len(PADDED) != len(OLD):
        sys.exit("replacement length does not match the vitaGL path")
    path = Path(sys.argv[1])
    data = path.read_bytes()
    count = data.count(OLD)
    if count != 1:
        sys.exit(f"{path} has {count} copies of the vitaGL path")
    path.write_bytes(data.replace(OLD, PADDED, 1))
    print(f"{path}: vitaGL path replaced with ur0:data/libshacccg.suprx")


if __name__ == "__main__":
    main()
