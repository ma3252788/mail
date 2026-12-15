"""Packs files so that only the holder of a private key reads them: the
outlines a run reads out of the system stay on the machine, and what leaves it
is this packet. A fresh key locks the files, and the public key locks that key.

    sealed.py new PRIVATE PUBLIC      makes a key pair
    sealed.py open PRIVATE PACKET OUT unpacks a packet into the folder OUT
"""

import io
import os
import struct
import sys
import tarfile

from cryptography.fernet import Fernet
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import padding, rsa

MARK = b"FLSEAL1\n"


def wrap():
    return padding.OAEP(mgf=padding.MGF1(algorithm=hashes.SHA256()), algorithm=hashes.SHA256(), label=None)


def pack(files, public_path):
    """`files` maps a name inside the packet to its bytes."""
    plain = io.BytesIO()
    with tarfile.open(fileobj=plain, mode="w:gz") as archive:
        for name in sorted(files):
            entry = tarfile.TarInfo(name)
            entry.size = len(files[name])
            archive.addfile(entry, io.BytesIO(files[name]))
    with open(public_path, "rb") as file:
        public = serialization.load_pem_public_key(file.read())
    key = Fernet.generate_key()
    locked_key = public.encrypt(key, wrap())
    return MARK + struct.pack(">I", len(locked_key)) + locked_key + Fernet(key).encrypt(plain.getvalue())


def unpack(packet, private_path):
    if not packet.startswith(MARK):
        raise ValueError("not a packet of this tool")
    (length,) = struct.unpack(">I", packet[len(MARK) : len(MARK) + 4])
    start = len(MARK) + 4
    with open(private_path, "rb") as file:
        private = serialization.load_pem_private_key(file.read(), password=None)
    key = private.decrypt(packet[start : start + length], wrap())
    plain = Fernet(key).decrypt(packet[start + length :])
    files = {}
    with tarfile.open(fileobj=io.BytesIO(plain), mode="r:gz") as archive:
        for entry in archive:
            if entry.isfile():
                files[entry.name] = archive.extractfile(entry).read()
    return files


def main():
    if len(sys.argv) == 4 and sys.argv[1] == "new":
        private = rsa.generate_private_key(public_exponent=65537, key_size=3072)
        descriptor = os.open(sys.argv[2], os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        with os.fdopen(descriptor, "wb") as file:
            file.write(
                private.private_bytes(
                    serialization.Encoding.PEM, serialization.PrivateFormat.PKCS8, serialization.NoEncryption()
                )
            )
        with open(sys.argv[3], "wb") as file:
            file.write(
                private.public_key().public_bytes(
                    serialization.Encoding.PEM, serialization.PublicFormat.SubjectPublicKeyInfo
                )
            )
        return
    if len(sys.argv) == 5 and sys.argv[1] == "open":
        with open(sys.argv[3], "rb") as file:
            files = unpack(file.read(), sys.argv[2])
        for name, data in files.items():
            if name.startswith("/") or ".." in name.split("/"):
                raise ValueError("a name that leaves the folder: %r" % name)
            path = os.path.join(sys.argv[4], name)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "wb") as file:
                file.write(data)
        print("%d files" % len(files))
        return
    sys.exit(__doc__)


if __name__ == "__main__":
    main()
