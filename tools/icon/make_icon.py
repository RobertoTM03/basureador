"""Genera assets/icon.ico (multitamaño) y assets/logo.png a partir de tools/icon/logo-original.png.

Recorta alrededor del dibujo para que se vea grande en tamaños pequeños, y redondea las esquinas.
Uso: python tools/icon/make_icon.py        (necesita Pillow)
"""
import io
import struct
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "tools" / "icon" / "logo-original.png"

# Cuadrado de recorte (centro y lado, en píxeles de la imagen original) y radio de las esquinas.
CENTER = (628, 621)
SIDE = 960
RADIUS = 0.22            # fracción del lado
SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
MASTER = 1024


def rounded_master() -> Image.Image:
    im = Image.open(SRC).convert("RGB")
    l, t = CENTER[0] - SIDE // 2, CENTER[1] - SIDE // 2
    im = im.crop((l, t, l + SIDE, t + SIDE)).resize((MASTER, MASTER), Image.LANCZOS).convert("RGBA")
    k = 4  # supermuestreo de la máscara para que el borde salga suave
    mask = Image.new("L", (MASTER * k, MASTER * k), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, MASTER * k - 1, MASTER * k - 1), radius=int(MASTER * k * RADIUS), fill=255)
    im.putalpha(mask.resize((MASTER, MASTER), Image.LANCZOS))
    return im


def png_bytes(im: Image.Image) -> bytes:
    b = io.BytesIO()
    im.save(b, "PNG", optimize=True)
    return b.getvalue()


def write_ico(frames: list[tuple[int, bytes]], path: Path) -> None:
    head = struct.pack("<HHH", 0, 1, len(frames))
    off = 6 + 16 * len(frames)
    entries, blobs = b"", b""
    for size, data in frames:
        entries += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), off + len(blobs))
        blobs += data
    path.write_bytes(head + entries + blobs)


def main() -> None:
    m = rounded_master()
    frames = [(s, png_bytes(m.resize((s, s), Image.LANCZOS))) for s in SIZES]
    write_ico(frames, ROOT / "assets" / "icon.ico")
    (ROOT / "assets" / "logo.png").write_bytes(png_bytes(m.resize((128, 128), Image.LANCZOS)))
    print("icon.ico:", (ROOT / "assets" / "icon.ico").stat().st_size, "bytes;",
          "logo.png:", (ROOT / "assets" / "logo.png").stat().st_size, "bytes")


if __name__ == "__main__":
    main()
