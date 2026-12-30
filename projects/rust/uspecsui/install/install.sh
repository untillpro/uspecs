#!/bin/sh
# Installs the alpha of uspecsui, the newest build of main, on a Mac with Apple Silicon, on Linux on x64, and on Windows in Git Bash or another
# shell of MSYS2:
#   curl -fsSL https://github.com/untillpro/uspecs/releases/download/uspecsui-alpha/install.sh | sh
# Each build is kept in a folder of its own, named by the hash of its archive; ~/.uspecsui/current points to the one installed, a symlink on
# macOS and Linux and a junction on Windows, and ~/.uspecsui/current/bin is on PATH, through the startup file of the shell, and on Windows
# through the PATH of the user too. Run again, it installs the newest build, and removes the others. Update and Restart of the app, src/update.rs,
# installs as this script does, and a change of the one is made in the other, uspecsui/CR-2 of the specification of the project.
# USPECSUI_RELEASE takes the release from elsewhere, e.g. a folder, file:///...; USPECSUI_HOME installs into a folder in place of ~/.uspecsui,
# and leaves the PATH as it is: both for the test install_sh_alike of src/update.rs, which installs into two homes and compares them.
set -eu

release=${USPECSUI_RELEASE:-https://github.com/untillpro/uspecs/releases/download/uspecsui-alpha}
root=${USPECSUI_HOME:-$HOME/.uspecsui}

fail() {
  echo "uspecsui: $1" >&2
  exit 1
}

case "$(uname -s)-$(uname -m)" in
Darwin-arm64) platform=darwin-arm64 ;;
Linux-x86_64) platform=linux-x64 ;;
MINGW*-* | MSYS*-*) platform=win32-x64 ;; # Windows on Arm runs the app for x64
*) fail "no alpha for $(uname -s)-$(uname -m); there is one for macOS on Apple Silicon, one for Linux on x64, and one for Windows" ;;
esac
asset="uspecsui-$platform.tar.gz"

# The app starts with no older glibc than that it is built with, nor with another C library, as that of Alpine
if [ $platform = linux-x64 ]; then
  glibc=$(getconf GNU_LIBC_VERSION 2>/dev/null | sed -n 's/^glibc 2\.\([0-9]*\).*/\1/p')
  [ "${glibc:-0}" -ge 35 ] || fail "the alpha needs glibc 2.35 or later, as Ubuntu 22.04 and Debian 12 have"
fi

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$@"; else shasum -a 256 "$@"; fi
}

tmp=$(mktemp -d)
partial="$root/.partial-sh-$$"
trap 'rm -rf "$tmp" "$partial"' EXIT
# Written by the shell, not by curl -o, which the curl of Git Bash, a program of Windows, cannot write to a path of MSYS2 when
# MSYS_NO_PATHCONV is set. curl marks nothing with com.apple.quarantine or the Mark of the Web, so neither Gatekeeper nor SmartScreen stops
# the app, which no developer signs
curl -fsSL "$release/$asset" >"$tmp/$asset" || fail "cannot download $release/$asset"
curl -fsSL "$release/SHA256SUMS" >"$tmp/SHA256SUMS" || fail "cannot download $release/SHA256SUMS"
# The hash of the archive, against the line of it in SHA256SUMS, which is "<hash>  <name>", or "<hash> *<name>", as sha256sum of MSYS2
# writes it. Compared here, and not by sha256 -c, which the sha256sum of macOS, a program of the family of md5, takes only from a file, not
# from a pipe, and which, given no line at all, says nothing is wrong
sum=$(sha256 "$tmp/$asset" | cut -d' ' -f1)
expected=$(grep "[ *]$asset\$" "$tmp/SHA256SUMS" | cut -d' ' -f1)
[ -n "$expected" ] && [ "$sum" = "$expected" ] || fail "$asset does not match SHA256SUMS"

hash=$(printf '%s' "$sum" | cut -c1-12)
build="$root/builds/$hash"
# Unpacked beside the builds, and moved in whole, as the update does: the temporary folder can be on another disk, from which mv copies, and
# a copy cut short would be taken for a build
if [ ! -d "$build" ]; then
  mkdir -p "$partial" "$root/builds"
  tar -xzf "$tmp/$asset" -C "$partial"
  mv "$partial" "$build"
fi

# current, made again: rm removes a symlink, and a junction too, not the folder it points to. mklink is given paths relative to root, so
# that cmd is handed no path to quote, and the conversion of paths of MSYS2 is off, which would take /c for a drive
rm -f "$root/current"
case $platform in
darwin-arm64 | linux-x64) ln -s "$build" "$root/current" ;;
*) (cd "$root" && MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL='*' cmd /c "mklink /J current builds\\$hash" >/dev/null) ;;
esac
for old in "$root"/builds/*; do
  [ "$old" = "$build" ] || rm -rf "$old" || true # on Windows, a build that runs stays, until the next install
done

# A home of its own is installed, and nothing more: the PATH is that of ~/.uspecsui
if [ -n "${USPECSUI_HOME:-}" ]; then
  echo "Installed in $root/builds/$hash"
  exit 0
fi

# PATH, in the startup file of the login shell, in a block of its own, as Homebrew does; new terminals see it. bash reads the first of
# .bash_profile, .bash_login, and .profile it finds, and .bashrc only through it, so a new .bash_profile reads .bashrc. On Linux, that of
# every interactive shell, as a new terminal there starts no login shell
case "$platform:${SHELL:-}" in
linux-x64:*/zsh) profile="$HOME/.zshrc" ;;
linux-x64:*/bash | linux-x64:) profile="$HOME/.bashrc" ;;
linux-x64:*) profile= ;; # e.g. fish, whose files are not of sh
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
# What is told on Windows is a path of Windows, as cygpath writes it, not one of MSYS2, /c/Users/...
shown() {
  case $platform in
  win32-x64) cygpath -w "$1" ;;
  *) printf '%s\n' "$1" ;;
  esac
}
if [ -z "$profile" ]; then
  echo "Add to the PATH of your shell, $SHELL: $root/current/bin"
elif grep -qs '^# >>> uspecsui >>>$' "$profile"; then
  echo "On PATH already: $(shown "$root/current/bin"), in $(shown "$profile")"
else
  printf '\n# >>> uspecsui >>>\nexport PATH="$HOME/.uspecsui/current/bin:$PATH"\n# <<< uspecsui <<<\n' >>"$profile"
  echo "Added to PATH: $(shown "$root/current/bin"), in $(shown "$profile")"
fi

# On Windows, the PATH of the user too, in the registry, as rustup and uv do: Git Bash takes PATH from Windows, so a bash that reads no
# startup file, as one started from cmd does, finds uspecsui as well. The value stays REG_EXPAND_SZ, its %VARIABLES% unexpanded; a
# variable set and removed through .NET tells the windows of Windows that the environment changed. powershell is given no stdin, which
# is this script when it comes through curl | sh, and says added or present, with the \r of Windows after it
if [ $platform = win32-x64 ]; then
  add_to_path=$(
    cat <<'EOF'
$dir = $env:USPECSUI_BIN
$key = Get-Item -LiteralPath 'HKCU:\Environment'
$path = $key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
if (($path -split ';') -notcontains $dir) {
  $new = if ($path) { $dir + ';' + $path } else { $dir }
  New-ItemProperty -LiteralPath 'HKCU:\Environment' -Name Path -PropertyType ExpandString -Value $new -Force | Out-Null
  $dummy = 'uspecsui-' + [guid]::NewGuid()
  [Environment]::SetEnvironmentVariable($dummy, '1', 'User')
  [Environment]::SetEnvironmentVariable($dummy, [NullString]::Value, 'User')
  'added'
} else {
  'present'
}
EOF
  )
  bin=$(cygpath -w "$root/current/bin")
  case $(USPECSUI_BIN=$bin MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL='*' powershell.exe -NoProfile -NonInteractive -Command "$add_to_path" </dev/null) in
  added*) echo "Added to PATH: $bin, in the PATH of the user of Windows" ;;
  present*) echo "On PATH already: $bin, in the PATH of the user of Windows" ;;
  *) echo "uspecsui: cannot add $bin to the PATH of the user of Windows" >&2 ;;
  esac
fi

# On Linux, the libraries of the system that the app needs, WebKitGTK first, are not in the archive: without them it does not start, so what
# is missing is told, with the command that installs it, which is never run here, as it needs the rights of root
if [ $platform = linux-x64 ]; then
  missing=$(ldd "$build/app/uspecsui" 2>/dev/null | sed -n 's/^[[:space:]]*\([^ ]*\) => not found.*/\1/p' | sort -u | tr '\n' ' ')
  if [ -n "$missing" ]; then
    echo "uspecsui is installed, but does not start until the system has: $missing"
    if command -v apt-get >/dev/null 2>&1; then
      echo "Install WebKitGTK, which brings them: sudo apt install libwebkit2gtk-4.1-0"
    elif command -v dnf >/dev/null 2>&1; then
      echo "Install WebKitGTK, which brings them: sudo dnf install webkit2gtk4.1"
    elif command -v pacman >/dev/null 2>&1; then
      echo "Install WebKitGTK, which brings them: sudo pacman -S webkit2gtk-4.1"
    else
      echo "Install WebKitGTK 4.1, which brings them, with the package manager of the system"
    fi
    echo "Then, in a new terminal: uspecsui path/to/spec"
    exit 0
  fi
fi

"$build/bin/uspecsui" --version
case ":$PATH:" in
*":$root/current/bin:"*) ;;
*)
  case $platform in
  darwin-arm64 | linux-x64) echo "Open a new terminal, then: uspecsui path/to/spec" ;;
  *) echo "Open a new terminal, then: uspecsui path/to/spec; if it is not found, restart the app the terminal runs in, such as ConEmu or VS Code" ;;
  esac
  ;;
esac
