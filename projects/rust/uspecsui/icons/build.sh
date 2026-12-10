#!/bin/sh
# Writes icon.icns, icon.ico, and icon.png from icon.svg and from icon-small.svg, which is drawn for 48 px and less, where the editor sheet
# of icon.svg is too small to read, and assets.css of its design system in the Library of the specification, design-systems/uspecs. Needs rsvg-convert and python3
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# The two drawings in the design system of uspecsui in the Library, as data URIs, which its pages draw; first, as it needs base64 only
ds=../../../../specs/library/design-systems/uspecs
{
  echo '/* The app icon, written by projects/rust/uspecsui/icons/build.sh from icon.svg and icon-small.svg */'
  echo ':root {'
  echo "  --image-app-icon: url(\"data:image/svg+xml;base64,$(base64 <icon.svg | tr -d '\n')\");"
  echo "  --image-app-icon-small: url(\"data:image/svg+xml;base64,$(base64 <icon-small.svg | tr -d '\n')\");"
  echo '}'
} >"$ds/assets.css"

# macOS keeps the margin of its icon grid at every size; Windows fills the square
sed 's/viewBox="0 0 1024 1024"/viewBox="68 68 888 888"/' icon.svg >"$tmp/win.svg"
sed 's/viewBox="0 0 64 64"/viewBox="-5.25 -5.25 74.5 74.5"/' icon-small.svg >"$tmp/mac-small.svg"

png() { rsvg-convert -w "$2" -h "$2" "$1" -o "$tmp/$3-$2.png"; }
for s in 16 32 64; do png "$tmp/mac-small.svg" "$s" mac-small; done
for s in 128 256 512 1024; do png icon.svg "$s" mac; done
for s in 16 20 24 32 40 48; do png icon-small.svg "$s" win; done
for s in 64 128 256; do png "$tmp/win.svg" "$s" win; done
cp "$tmp/mac-1024.png" icon.png

# Both formats hold PNGs as they are: an icns has a type for each size, 16 pt and 32 pt at 1x and 2x drawn small; an ico has a directory
python3 - "$tmp" <<'EOF'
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
