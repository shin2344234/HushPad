"""Builds assets/hushpad.ico from the logo SVGs with resvg.

    cargo install resvg --locked
    python tools/make-icon.py

Sizes up to 24 px use hushpad-small.svg, which gives the padlock more of
the square so it stays readable in the tray. Each size is stored as PNG,
which Windows has read from .ico files since Vista.
"""

import pathlib
import struct
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
SIZES = [16, 20, 24, 32, 40, 48, 64, 256]


def render(svg: pathlib.Path, size: int, out: pathlib.Path) -> bytes:
    subprocess.run(["resvg", "-w", str(size), "-h", str(size), str(svg), str(out)], check=True)
    return out.read_bytes()


def main() -> None:
    images = []
    with tempfile.TemporaryDirectory() as tmp:
        for size in SIZES:
            svg = ASSETS / ("hushpad-small.svg" if size <= 24 else "hushpad.svg")
            images.append((size, render(svg, size, pathlib.Path(tmp) / f"{size}.png")))

    header = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    entries, data = b"", b""
    for size, png in images:
        dim = 0 if size >= 256 else size
        entries += struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(png), offset + len(data))
        data += png
    (ASSETS / "hushpad.ico").write_bytes(header + entries + data)
    print(f"wrote assets/hushpad.ico with {len(images)} sizes")


if __name__ == "__main__":
    main()
