#!/usr/bin/env bash
# Crea i pacchetti in packaging/dist.
#   ./packaging/build.sh                 tutti
#   ./packaging/build.sh flatpak exe     solo alcuni (flatpak deb appimage exe)
# Servono: python3, curl, podman, flatpak con org.freedesktop.Platform 25.08.
set -euo pipefail
ID=org.palmix.Themes
LINUX=x86_64-unknown-linux-gnu
WIN=x86_64-pc-windows-gnu

here="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
root="$(dirname "$here")"
VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -1)"
[ -n "$VERSION" ]
dist="$here/dist"
cache="${PALMIX_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/palmix-build}"
work="$(mktemp -d)"
trap 'rm -rf -- "${work:?}"' EXIT
mkdir -p "$dist" "$cache"
[ $# -gt 0 ] || set -- flatpak deb appimage exe

tool() {  # compile|tools, comando nel contenitore; il progetto si legge soltanto
  local image=localhost/palmix-$1
  [ -f "$work/$1.image" ] || podman build -q --target "$1" -t "$image" -f "$here/Containerfile" "$here" > "$work/$1.image"
  shift
  podman run --rm --security-opt label=disable -v "$root:/themes:ro" -v "$cache:/cache" -v "$work:/work" -v "$dist:/out" -w /themes \
    -e CARGO_HOME=/cache/cargo -e CARGO_TARGET_DIR=/cache/temi -e RUSTFLAGS="--remap-path-prefix=/cache/cargo=/cargo" "$image" "$@"
}

payload() {  # cartella, target, eseguibile
  [ ! -d "$1" ] || return 0
  tool compile cargo build --release --locked --target "$2" --bin palmix-themes
  tool compile cargo metadata --format-version 1 --locked --filter-platform "$2" > "$work/$2.json"
  sed -i "s|\"/cache/|\"$cache/|g" "$work/$2.json"
  mkdir -p "$1"
  cp "$cache/temi/$2/release/$3" "$1/"
  cp "$root/LICENSE" "$1/LICENSE.txt"
  python3 "$here/licenses.py" "$work/$2.json" "$1/LICENSES-THIRD-PARTY.txt"
}

files() {  # cartella usr o equivalente
  payload "$work/linux" $LINUX palmix-themes
  mkdir -p "$1"/{bin,share/applications,share/icons/hicolor/256x256/apps,share/doc/palmix-themes}
  cp "$work/linux/palmix-themes" "$1/bin/"
  cp "$work"/linux/LICENSE* "$1/share/doc/palmix-themes/"
  cp "$here/$ID.desktop" "$1/share/applications/"
  cp "$here/icon.png" "$1/share/icons/hicolor/256x256/apps/$ID.png"
}

make_flatpak() {
  local d="$work/flatpak"
  flatpak build-init "$d" $ID org.freedesktop.Platform org.freedesktop.Platform 25.08
  files "$d/files"
  # vede soltanto le impostazioni di PalMix, dove sta il file del tema
  flatpak build-finish "$d" --command=palmix-themes --share=ipc --socket=wayland --socket=fallback-x11 \
    --filesystem=xdg-config/palmix --filesystem='~/.var/app/org.palmix.PalMix/config/palmix'
  flatpak build-export "$work/repo" "$d" stable >/dev/null
  flatpak build-bundle "$work/repo" "$dist/PalMix-Themes-$VERSION.flatpak" $ID stable \
    --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo
}

make_deb() {
  local d="$work/deb"
  files "$d/usr"
  mkdir "$d/DEBIAN"
  cat > "$d/DEBIAN/control" <<C
Package: palmix-themes
Version: $VERSION
Architecture: amd64
Maintainer: PalMix <palmix@localhost>
Installed-Size: $(du -sk "$d/usr" | cut -f1)
Depends: libc6 (>= 2.31), libgcc-s1, libfontconfig1, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libwayland-client0, xdg-utils
Suggests: palmix (>= 2.0.1)
Section: utils
Priority: optional
Description: Changes the colors and layout of PalMix while you watch
 Ready-made themes, any color, four layouts and three sound styles for PalMix,
 the microphone mixer with voice changer and soundboard.
C
  find "$d" -type d -exec chmod 755 {} +
  find "$d" -type f -exec chmod 644 {} +
  chmod 755 "$d/usr/bin/palmix-themes"
  tool tools dpkg-deb --root-owner-group -Zxz --build /work/deb "/out/palmix-themes_${VERSION}_amd64.deb" >/dev/null
}

make_appimage() {  # un file solo: il runtime ufficiale (fisso) seguito dal programma compresso
  local d="$work/appimage" runtime="$cache/appimage-runtime-20251108"
  local out="$dist/PalMix-Themes-$VERSION-x86_64.AppImage"
  if [ ! -f "$runtime" ]; then
    curl -fL --retry 3 -o "$runtime.part" https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
    echo "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d  $runtime.part" | sha256sum -c --quiet
    mv "$runtime.part" "$runtime"
  fi
  payload "$work/linux" $LINUX palmix-themes
  cp -r "$work/linux" "$d"
  cat "$here/appimage-LICENSE.txt" >> "$d/LICENSES-THIRD-PARTY.txt"
  { cat "$here/$ID.desktop"; echo "X-AppImage-Version=$VERSION"; } > "$d/$ID.desktop"
  cp "$here/icon.png" "$d/$ID.png"
  ln -s $ID.png "$d/.DirIcon"
  ln -s palmix-themes "$d/AppRun"
  chmod -R u=rwX,go=rX "$d"
  tool tools mksquashfs /work/appimage /work/appimage.squashfs -root-owned -noappend -no-progress -quiet \
    -comp zstd -Xcompression-level 22 -b 1M
  cat "$runtime" "$work/appimage.squashfs" > "$out"
  chmod 755 "$out"
}

make_exe() {  # un file solo, senza installazione; le licenze stanno accanto, nello zip
  payload "$work/win" $WIN palmix-themes.exe
  mv "$work/win/palmix-themes.exe" "$work/win/PalMix-Themes.exe"
  (cd "$work/win" && python3 -m zipfile -c "$dist/PalMix-Themes-$VERSION-windows.zip" ./*)
}

for t in "$@"; do echo "== $t"; "make_$t"; done
ls -lh "$dist"
