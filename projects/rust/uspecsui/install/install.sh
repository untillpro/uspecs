#!/bin/sh
# Installs the alpha of uspecsui, the newest build of main, on a Mac with Apple Silicon, and on Windows in Git Bash or another shell of MSYS2:
#   curl -fsSL https://github.com/untillpro/uspecs/releases/download/uspecsui-alpha/install.sh | sh
# Each build is kept in a folder of its own, named by the hash of its archive; ~/.uspecsui/current points to the one installed, a symlink on
# macOS and a junction on Windows, and ~/.uspecsui/current/bin is on PATH. Run again, it installs the newest build, and removes the others.
set -eu

release=https://github.com/untillpro/uspecs/releases/download/uspecsui-alpha
root="$HOME/.uspecsui"

fail() {
  echo "uspecsui: $1" >&2
  exit 1
}

case "$(uname -s)-$(uname -m)" in
Darwin-arm64) platform=darwin-arm64 ;;
MINGW*-* | MSYS*-*) platform=win32-x64 ;; # Windows on Arm runs the app for x64
*) fail "no alpha for $(uname -s)-$(uname -m); there is one for macOS on Apple Silicon, and one for Windows" ;;
esac
asset="uspecsui-$platform.tar.gz"

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$@"; else shasum -a 256 "$@"; fi
}

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# Written by the shell, not by curl -o, which the curl of Git Bash, a program of Windows, cannot write to a path of MSYS2 when
# MSYS_NO_PATHCONV is set. curl marks nothing with com.apple.quarantine or the Mark of the Web, so neither Gatekeeper nor SmartScreen stops
# the app, which no developer signs
curl -fsSL "$release/$asset" >"$tmp/$asset" || fail "cannot download $release/$asset"
curl -fsSL "$release/SHA256SUMS" >"$tmp/SHA256SUMS" || fail "cannot download $release/SHA256SUMS"
# A line of SHA256SUMS is "<hash>  <name>", or "<hash> *<name>", as sha256sum of MSYS2 writes it
(cd "$tmp" && grep "[ *]$asset\$" SHA256SUMS | sha256 -c --status) || fail "$asset does not match SHA256SUMS"

hash=$(sha256 "$tmp/$asset" | cut -c1-12)
build="$root/builds/$hash"
if [ ! -d "$build" ]; then
  mkdir -p "$tmp/build" "$root/builds"
  tar -xzf "$tmp/$asset" -C "$tmp/build"
  mv "$tmp/build" "$build"
fi

# current, made again: rm removes a symlink, and a junction too, not the folder it points to. mklink is given paths relative to root, so
# that cmd is handed no path to quote, and the conversion of paths of MSYS2 is off, which would take /c for a drive
rm -f "$root/current"
case $platform in
darwin-arm64) ln -s "$build" "$root/current" ;;
*) (cd "$root" && MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL='*' cmd /c "mklink /J current builds\\$hash" >/dev/null) ;;
esac
for old in "$root"/builds/*; do
  [ "$old" = "$build" ] || rm -rf "$old" || true # on Windows, a build that runs stays, until the next install
done

# PATH, in the startup file of the login shell, in a block of its own, as Homebrew does; new terminals see it. bash reads the first of
# .bash_profile, .bash_login, and .profile it finds, and .bashrc only through it, so a new .bash_profile reads .bashrc
case "${SHELL:-}" in
*/zsh) profile="$HOME/.zprofile" ;;
*)
  profile=
  for name in .bash_profile .bash_login .profile; do
    if [ -f "$HOME/$name" ]; then
      profile="$HOME/$name"
      break
    fi
  done
  if [ -z "$profile" ]; then
    profile="$HOME/.bash_profile"
    if [ -f "$HOME/.bashrc" ]; then echo 'test -f ~/.bashrc && . ~/.bashrc' >"$profile"; fi
  fi
  ;;
esac
if ! grep -qs '^# >>> uspecsui >>>$' "$profile"; then
  printf '\n# >>> uspecsui >>>\nexport PATH="$HOME/.uspecsui/current/bin:$PATH"\n# <<< uspecsui <<<\n' >>"$profile"
fi

"$build/bin/uspecsui" --version
case ":$PATH:" in
*":$root/current/bin:"*) ;;
*) echo "Open a new terminal, or run: export PATH=\"\$HOME/.uspecsui/current/bin:\$PATH\"" ;;
esac
