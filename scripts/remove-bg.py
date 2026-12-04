#!/usr/bin/env python3
"""Strip the flat white background from the Triss artwork and export transparent WebPs."""
from PIL import Image, ImageDraw, ImageFilter

SOURCES = {
    "sitted": "sitted.jpeg",
    "sitted-blush": "sitted-blush.jpeg",
    "on-all-four": "on-all-four.jpeg",
    "back-on-all-four": "back-on-all-four.jpeg",
}

MAGENTA = (255, 0, 255)
OUT_WIDTH = 800


def cut_out(path: str) -> Image.Image:
    img = Image.open(path).convert("RGB")

    # Flood fill everything connected to the border that is close to white.
    ImageDraw.floodfill(img, (0, 0), MAGENTA, thresh=60)
    ImageDraw.floodfill(img, (img.width - 1, 0), MAGENTA, thresh=60)
    ImageDraw.floodfill(img, (0, img.height - 1), MAGENTA, thresh=60)
    ImageDraw.floodfill(img, (img.width - 1, img.height - 1), MAGENTA, thresh=60)

    px = img.load()
    w, h = img.size
    alpha = Image.new("L", (w, h), 255)
    a = alpha.load()
    for y in range(h):
        for x in range(w):
            if px[x, y] == MAGENTA:
                a[x, y] = 0

    # Pull the cut in a hair and feather it so no white fringe survives.
    alpha = alpha.filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(0.7))

    out = Image.open(path).convert("RGBA")
    out.putalpha(alpha)

    scale = OUT_WIDTH / out.width
    out = out.resize((OUT_WIDTH, round(out.height * scale)), Image.LANCZOS)
    return out


def main() -> None:
    for name, src in SOURCES.items():
        art = cut_out(src)
        dest = f"public/triss/{name}.webp"
        art.save(dest, "WEBP", quality=92, method=6)
        print(f"{dest}: {art.size}")


if __name__ == "__main__":
    main()
