#!/usr/bin/env python3
"""Packs every file of a folder into one packet that only the holder of the
private key opens (sealed.py), so that pictures of symbols leave the runner
unreadable.

    seal.py PUBLIC FOLDER PACKET
"""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import sealed


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    public, folder, packet = sys.argv[1:]
    files = {}
    for root, _folders, names in os.walk(folder):
        for name in names:
            path = os.path.join(root, name)
            with open(path, "rb") as file:
                files[os.path.relpath(path, folder).replace(os.sep, "/")] = file.read()
    if not files:
        sys.exit("nothing to seal in %s" % folder)
    with open(packet, "wb") as file:
        file.write(sealed.pack(files, public))
    print("%d files sealed, %d bytes" % (len(files), os.path.getsize(packet)))


if __name__ == "__main__":
    main()
