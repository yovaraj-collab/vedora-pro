#!/usr/bin/env python3
"""Pack the built Windows app into an MSIX for the Microsoft Store.

Needs only Python 3. The result is unsigned, which is what the Store expects:
Microsoft signs it after certification.

    python scripts/make-msix.py target/release/vedora-pro.exe VedoraPro.msix

The package identity is read from packaging/msix/identity.json. Copy the values
from Partner Center > your app > Product identity before uploading.
"""

import argparse
import base64
import hashlib
import json
import pathlib
import re
import struct
import zlib
from xml.sax.saxutils import escape, quoteattr

ROOT = pathlib.Path(__file__).resolve().parent.parent
MSIX = ROOT / "packaging" / "msix"
BLOCK = 65536
DOS_DATE = (2026 - 1980) << 9 | 1 << 5 | 1
STORED_TYPES = {".png"}
CONTENT_TYPES = {
    "dll": "application/x-msdownload",
    "exe": "application/x-msdownload",
    "md": "text/plain",
    "png": "image/png",
    "txt": "text/plain",
    "xml": "application/vnd.ms-appx.manifest+xml",
}


class Package:
    """A zip whose files are compressed in the 64 KB blocks an MSIX block map describes."""

    def __init__(self):
        self.data = bytearray()
        self.directory = bytearray()
        self.count = 0
        self.block_map = []

    def add(self, name, content, in_block_map=True):
        store = pathlib.PurePosixPath(name).suffix in STORED_TYPES or not content
        blocks, body = [], bytearray()
        deflate = zlib.compressobj(9, zlib.DEFLATED, -15)
        for start in range(0, len(content), BLOCK):
            raw = content[start : start + BLOCK]
            digest = base64.b64encode(hashlib.sha256(raw).digest()).decode()
            if store:
                body += raw
                blocks.append(f'<Block Hash="{digest}"/>')
            else:
                # A full flush makes every block readable on its own.
                packed = deflate.compress(raw) + deflate.flush(zlib.Z_FULL_FLUSH)
                body += packed
                blocks.append(f'<Block Hash="{digest}" Size="{len(packed)}"/>')
        if not store:
            body += deflate.flush(zlib.Z_FINISH)

        encoded = name.encode("ascii")
        fields = struct.pack(
            "<HHHHHIIIHH", 20, 0, 0 if store else 8, 0, DOS_DATE,
            zlib.crc32(content), len(body), len(content), len(encoded), 0,
        )
        offset = len(self.data)
        header = b"PK\x03\x04" + fields + encoded
        self.data += header + body
        self.directory += b"PK\x01\x02" + struct.pack("<H", 20) + fields
        self.directory += struct.pack("<HHHII", 0, 0, 0, 0, offset) + encoded
        self.count += 1
        if in_block_map:
            path = quoteattr(name.replace("/", "\\"))
            self.block_map.append(
                f'<File Name={path} Size="{len(content)}" LfhSize="{len(header)}">{"".join(blocks)}</File>'
            )

    def finish(self):
        block_map = (
            '<?xml version="1.0" encoding="UTF-8" standalone="no"?>\n'
            '<BlockMap xmlns="http://schemas.microsoft.com/appx/2010/blockmap" '
            'HashMethod="http://www.w3.org/2001/04/xmlenc#sha256">'
            + "".join(self.block_map)
            + "</BlockMap>"
        )
        self.add("AppxBlockMap.xml", block_map.encode(), in_block_map=False)
        types = "".join(f'<Default Extension="{e}" ContentType="{t}"/>' for e, t in CONTENT_TYPES.items())
        self.add(
            "[Content_Types].xml",
            (
                '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
                '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
                + types
                + '<Override PartName="/AppxBlockMap.xml" ContentType="application/vnd.ms-appx.blockmap+xml"/>'
                "</Types>"
            ).encode(),
            in_block_map=False,
        )
        end = b"PK\x05\x06" + struct.pack(
            "<HHHHIIH", 0, 0, self.count, self.count, len(self.directory), len(self.data), 0
        )
        return bytes(self.data + self.directory + end)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("exe", type=pathlib.Path)
    parser.add_argument("output", type=pathlib.Path)
    parser.add_argument("--identity", type=pathlib.Path, default=MSIX / "identity.json")
    args = parser.parse_args()

    identity = json.loads(args.identity.read_text("utf-8"))
    version = re.search(r'^version = "(\d+\.\d+\.\d+)', (ROOT / "Cargo.toml").read_text("utf-8"), re.M)[1]
    # The Store reserves the fourth number, so it stays 0.
    values = {**identity, "version": f"{version}.0"}
    manifest = (MSIX / "AppxManifest.xml").read_text("utf-8")
    for key, value in values.items():
        manifest = manifest.replace("{%s}" % key, escape(value, {'"': "&quot;"}))

    package = Package()
    package.add("vedora-pro.exe", args.exe.read_bytes())
    loader = args.exe.with_name("WebView2Loader.dll")
    if loader.exists():
        package.add(loader.name, loader.read_bytes())
    for name in ("LICENSE", "THIRD-PARTY-LICENSES.md"):
        package.add(name if "." in name else f"{name}.txt", (ROOT / name).read_bytes())
    for image in sorted((MSIX / "Assets").glob("*.png")):
        package.add(f"Assets/{image.name}", image.read_bytes())
    package.add("AppxManifest.xml", manifest.encode())
    args.output.write_bytes(package.finish())
    print(f"{args.output} ({args.output.stat().st_size:,} bytes) as {identity['name']} {values['version']}")


if __name__ == "__main__":
    main()
