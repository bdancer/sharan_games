"""The app's icon, install/raze.png (256 x 256): an R on Sharan's tile, its leg of orange scales.

uv run tools/icon.py   draws it with Google Chrome without a window (headless), on a see-through background.
"""

import subprocess
import sys
import tempfile
from pathlib import Path

CHROME = r"C:\Program Files\Google\Chrome\Application\chrome.exe"
SIDE = 256
OUT = Path(__file__).resolve().parent.parent / "install" / "raze.png"

TOP, LOW, SCALE, SCALE2, LINE = "#48528e", "#232842", "#ff9e64", "#ffb98c", "#2b2540"
RADIUS = 256 * 17 / 62  # Sharan's tile
# the leg: a band of fish scales, row by row so each lower row lies over the one above
LEG = "M114 132 H156 Q162 132 165 137 L198 196 Q203 206 192 206 H160 Q154 206 151 200 Z"
R = "M74 62 Q74 50 86 50 H142 Q190 50 190 96 Q190 142 142 142 H108 V194 Q108 206 96 206 H86 Q74 206 74 194 Z M108 80 V112 H140 Q156 112 156 96 Q156 80 140 80 Z"


def svg():
    scales = "".join(
        f'<circle cx="{x}" cy="{y}" r="12.5" fill="{SCALE2}" stroke="{LINE}" stroke-width="2.6"/>'
        for row, y in enumerate(range(128, 222, 11))
        for x in range(100 + (11 if row % 2 else 0), 214, 22)
    )
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="{SIDE}" height="{SIDE}">
  <defs>
    <linearGradient id="t" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{TOP}"/><stop offset="1" stop-color="{LOW}"/></linearGradient>
    <clipPath id="c"><rect width="256" height="256" rx="{RADIUS}"/></clipPath>
    <clipPath id="l"><path d="{LEG}"/></clipPath>
  </defs>
  <g clip-path="url(#c)">
    <rect width="256" height="256" fill="url(#t)"/>
    <g clip-path="url(#l)"><rect width="256" height="256" fill="{SCALE}"/>{scales}</g>
    <path d="{LEG}" fill="none" stroke="{LINE}" stroke-width="5" stroke-linejoin="round"/>
    <path fill="#c0caf5" fill-rule="evenodd" d="{R}"/>
  </g>
  <rect x="1.2" y="1.2" width="253.6" height="253.6" rx="{RADIUS - 1}" fill="none" stroke="#c0caf5" stroke-opacity=".22" stroke-width="2.4"/>
</svg>"""


def main():
    with tempfile.TemporaryDirectory() as tmp:
        page = Path(tmp) / "icon.html"
        page.write_text(
            f'<!DOCTYPE html><html><body style="margin:0;background:transparent">{svg()}</body></html>'
        )
        shot = Path(tmp) / "icon.png"
        subprocess.run(
            [
                CHROME,
                "--headless=new",
                "--disable-gpu",
                "--hide-scrollbars",
                "--default-background-color=00000000",
                f"--window-size={SIDE},{SIDE}",
                f"--screenshot={shot}",
                f"--user-data-dir={Path(tmp) / 'profile'}",
                page.as_uri(),
            ],
            check=True,
            capture_output=True,
        )
        data = shot.read_bytes()
    # PNG: the width and height lie in the IHDR chunk, 16 bytes in
    size = int.from_bytes(data[16:20], "big"), int.from_bytes(data[20:24], "big")
    if size != (SIDE, SIDE):
        sys.exit(f"Chrome drew {size}, not {SIDE} x {SIDE}")
    OUT.write_bytes(data)
    print(OUT)


if __name__ == "__main__":
    main()
