#!/bin/sh
# Writes icon.icns, icon.ico, icon.png, and icon-tile.png from icon.svg, the editor sheet in the dark frame, for macOS from 64 px, and from
# icon-tile.svg, the mark alone on the frame, for Windows at every size, as its task bar draws an icon as a shape that fills its place, and
# for macOS at 16 and 32 pt; and assets.css of its design system in the Library of the specification, design-systems/uspecs. Needs
# ImageMagick, `magick`, with its librsvg delegate, and Python, `python`
set -eu
cd "$(dirname "$0")"
# Beside the script and relative, so that a native Windows program, as magick, finds it too
tmp=$(mktemp -d ./.build.XXXXXX)
trap 'rm -rf "$tmp"' EXIT

# The two drawings in the design system of uspecsui in the Library, as data URIs, which its pages draw; first, as it needs base64 only
ds=../../../../specs/library/design-systems/uspecs
{
  echo '/* The app icon, written by projects/rust/uspecsui/icons/build.sh from icon.svg and icon-tile.svg */'
  echo ':root {'
  echo "  --image-app-icon: url(\"data:image/svg+xml;base64,$(base64 <icon.svg | tr -d '\n')\");"
  echo "  --image-app-icon-tile: url(\"data:image/svg+xml;base64,$(base64 <icon-tile.svg | tr -d '\n')\");"
  echo '}'
} >"$ds/assets.css"

# macOS keeps the margin of its icon grid at every size, the frame of the tile 62 of its 64 px; Windows fills the square
sed 's/viewBox="0 0 64 64"/viewBox="-6.5 -6.5 77 77"/' icon-tile.svg >"$tmp/mac-small.svg"

# Each PNG drawn at its size, the density scaled from the width of the drawing, 96 dpi at 1x; RGBA, with no time in it, so that a run
# again writes the same bytes
png() {
  width=$(sed -n 's/^<svg[^>]* width="\([0-9]*\)".*/\1/p' "$1")
  magick -background none -density "$(awk "BEGIN { print 96 * $2 / $width }")" "$1" -resize "$2x$2!" -strip \
    -define png:format=png32 -define png:exclude-chunks=date,time "$tmp/$3-$2.png"
}
for s in 16 32 64; do png "$tmp/mac-small.svg" "$s" mac-small; done
for s in 128 256 512 1024; do png icon.svg "$s" mac; done
for s in 16 20 24 32 40 48 64 128 256; do png icon-tile.svg "$s" win; done
cp "$tmp/mac-1024.png" icon.png
# The window icon of a debug build, which Windows draws in the task bar
cp "$tmp/win-256.png" icon-tile.png

# Both formats hold PNGs as they are: an icns has a type for each size, 16 pt and 32 pt at 1x and 2x drawn small; an ico has a directory
python - "$tmp" <<'EOF'
import struct, sys

tmp = sys.argv[1]
def read(name):
    with open(f"{tmp}/{name}.png", "rb") as f:
        return f.read()

icns = [("icp4", "mac-small-16"), ("ic11", "mac-small-32"), ("icp5", "mac-small-32"), ("ic12", "mac-small-64"),
        ("ic07", "mac-128"), ("ic13", "mac-256"), ("ic08", "mac-256"), ("ic14", "mac-512"), ("ic09", "mac-512"), ("ic10", "mac-1024")]
body = b"".join(t.encode() + struct.pack(">I", 8 + len(d)) + d for t, d in ((t, read(n)) for t, n in icns))
with open("icon.icns", "wb") as f:
    f.write(b"icns" + struct.pack(">I", 8 + len(body)) + body)

sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
data = [read(f"win-{s}") for s in sizes]
offset = 6 + 16 * len(sizes)
head = struct.pack("<HHH", 0, 1, len(sizes))
for s, d in zip(sizes, data):
    head += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(d), offset)
    offset += len(d)
with open("icon.ico", "wb") as f:
    f.write(head + b"".join(data))
EOF
