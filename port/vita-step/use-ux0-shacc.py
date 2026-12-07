#!/usr/bin/env python3
"""Point a linked infection-step ELF at the memory-card shader compiler.

This SDK's vitaGL opens ur0:data/external/libshacccg.suprx. The USB mount is
ux0, where the module lives at ux0:data/external/libshacccg.suprx. The two
paths are the same length, so the string in the ELF is replaced in place.
"""

import sys
from pathlib import Path

OLD = b"ur0:data/external/libshacccg.suprx"
NEW = b"ux0:data/external/libshacccg.suprx"


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit("usage: use-ux0-shacc.py ELF")
    path = Path(sys.argv[1])
    data = path.read_bytes()
    count = data.count(OLD)
    if count != 1:
        sys.exit(f"{path} has {count} copies of the ur0 path")
    path.write_bytes(data.replace(OLD, NEW, 1))
    print(f"{path}: ur0 path replaced with ux0:data/external/libshacccg.suprx")


if __name__ == "__main__":
    main()
