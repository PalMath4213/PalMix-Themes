# PalMix Themes

**English** · [Italiano](README.it.md)

A small program that changes the look of [PalMix](https://github.com/PalMath4213/PalMix) while you watch: colors, layout
and the style of the sounds.

![PalMix Themes](docs/screenshot.png)

- **24 ready-made themes**: one click and PalMix changes, without restarting.
- **Any color**: with the sliders or by typing its code, plus how strong it is and a black background.
- **4 layouts**: classic, mirrored, three columns, sounds only.
- **3 sound styles**: push buttons, colored tiles or a list, in three sizes, with square, normal or round corners.
- **Your own themes**: give them a name, save them and switch whenever you like.

It is a separate program derived from PalMix, and it needs PalMix **2.0.1 or newer**, opened at least once.
After you open PalMix Themes the first time, you can also reach it from the bottom of PalMix's controls (PalMix 2.0.2 or
newer; if PalMix is the Flatpak, install the Flatpak or the .deb of PalMix Themes too).

## Download

From the [latest release](https://github.com/PalMath4213/PalMix-Themes/releases/latest):

| System | File | How |
|---|---|---|
| Windows 10/11 | `PalMix-Themes-1.0.1-windows.zip` | extract it and open `PalMix-Themes.exe`, nothing to install |
| Any Linux with Flatpak | `PalMix-Themes-1.0.1.flatpak` | `flatpak install --user PalMix-Themes-1.0.1.flatpak` |
| Debian, Ubuntu, Mint | `palmix-themes_1.0.1_amd64.deb` | `sudo apt install ./palmix-themes_1.0.1_amd64.deb` |
| Any Linux, no installation | `PalMix-Themes-1.0.1-x86_64.AppImage` | make it executable and open it |

### From the terminal

**Bazzite, Fedora and any Linux with Flatpak**

```bash
curl -fLO https://github.com/PalMath4213/PalMix-Themes/releases/download/v1.0.1/PalMix-Themes-1.0.1.flatpak
flatpak install --user ./PalMix-Themes-1.0.1.flatpak
flatpak run org.palmix.Themes
```

**Debian, Ubuntu, Mint**

```bash
curl -fLO https://github.com/PalMath4213/PalMix-Themes/releases/download/v1.0.1/palmix-themes_1.0.1_amd64.deb
sudo apt install ./palmix-themes_1.0.1_amd64.deb
```

**Without installing (AppImage)**

```bash
curl -fLO https://github.com/PalMath4213/PalMix-Themes/releases/download/v1.0.1/PalMix-Themes-1.0.1-x86_64.AppImage
chmod +x PalMix-Themes-1.0.1-x86_64.AppImage
./PalMix-Themes-1.0.1-x86_64.AppImage
```

### Uninstall

**Flatpak**

```bash
flatpak uninstall --user org.palmix.Themes
```

**Debian, Ubuntu, Mint**

```bash
sudo apt remove palmix-themes
```

**AppImage**: delete the file

```bash
rm PalMix-Themes-1.0.1-x86_64.AppImage
```

**Windows**: delete the folder you extracted.

Your saved themes are kept, and PalMix keeps the last look you chose. To go back to the original one, pick the **PalMix** theme before uninstalling.

To delete your saved themes as well (they cannot be recovered):

```bash
# Flatpak
flatpak uninstall --user --delete-data org.palmix.Themes
```

```bash
# .deb or AppImage
rm -r ~/.config/palmix-themes
```

### Windows

The Windows version has not been tested on a real PC yet: if something is wrong, open an issue. Windows may warn that the
program is from an unknown publisher, because it is not signed.

## How it works

The theme is a small file, `theme.json`, in PalMix's settings folder. This program writes it, PalMix notices and redraws
itself. It does not touch your audio, sounds or other PalMix settings, and it does not use the network. The phone page of
PalMix follows the colors, not the layout.

## Build

Written in Rust with [Slint](https://slint.dev). `cargo run --release` opens it; `packaging/build.sh` creates the packages
(it needs podman, flatpak and the Freedesktop 25.08 runtime).

## License

[GPL-3.0](LICENSE), like PalMix. The licenses of the libraries are included in every package.
