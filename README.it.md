# PalMix Temi

[English](README.md) · **Italiano**

Un piccolo programma che cambia l'aspetto di [PalMix](https://github.com/PalMath4213/PalMix) mentre lo guardi: colori,
disposizione e stile dei suoni.

![PalMix Temi](docs/screenshot.png)

- **24 temi pronti**: un clic e PalMix cambia, senza riavviarlo.
- **Qualsiasi colore**: con i cursori o scrivendo il codice. Scegli anche quanto colorare e lo sfondo nero.
- **4 disposizioni**: classica, specchiata, tre colonne, solo suoni.
- **3 aspetti per i suoni**: pulsanti, riquadri colorati o elenco, in tre grandezze, con angoli squadrati, normali o tondi.
- **I tuoi temi**: dai un nome, salva e cambia quando vuoi.

È un programma a parte, derivato da PalMix. Serve PalMix **2.0.1 o più nuovo**, aperto almeno una volta.
Dopo averlo aperto la prima volta, lo raggiungi anche dal fondo dei comandi di PalMix (PalMix 2.0.2 o più nuovo; se PalMix
è il Flatpak, installa il Flatpak o il .deb anche di PalMix Temi).

## Scaricarlo

Dall'[ultima versione](https://github.com/PalMath4213/PalMix-Themes/releases/latest):

| Sistema | File | Come |
|---|---|---|
| Windows 10/11 | `PalMix-Themes-1.0.1-windows.zip` | estrailo e apri `PalMix-Themes.exe`, non si installa niente |
| Qualsiasi Linux con Flatpak | `PalMix-Themes-1.0.1.flatpak` | `flatpak install --user PalMix-Themes-1.0.1.flatpak` |
| Debian, Ubuntu, Mint | `palmix-themes_1.0.1_amd64.deb` | `sudo apt install ./palmix-themes_1.0.1_amd64.deb` |
| Qualsiasi Linux, senza installare | `PalMix-Themes-1.0.1-x86_64.AppImage` | rendilo eseguibile e aprilo |

### Dal terminale

**Bazzite, Fedora e qualsiasi Linux con Flatpak**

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

**Senza installare (AppImage)**

```bash
curl -fLO https://github.com/PalMath4213/PalMix-Themes/releases/download/v1.0.1/PalMix-Themes-1.0.1-x86_64.AppImage
chmod +x PalMix-Themes-1.0.1-x86_64.AppImage
./PalMix-Themes-1.0.1-x86_64.AppImage
```

### Disinstallare

**Flatpak**

```bash
flatpak uninstall --user org.palmix.Themes
```

**Debian, Ubuntu, Mint**

```bash
sudo apt remove palmix-themes
```

**AppImage**: cancella il file

```bash
rm PalMix-Themes-1.0.1-x86_64.AppImage
```

**Windows**: cancella la cartella che hai estratto.

I tuoi temi restano salvati, e PalMix tiene l'ultimo aspetto scelto. Se vuoi quello di partenza, scegli il tema **PalMix** prima di disinstallare.

Per cancellare anche i temi salvati (non si recuperano):

```bash
# Flatpak
flatpak uninstall --user --delete-data org.palmix.Themes
```

```bash
# .deb o AppImage
rm -r ~/.config/palmix-themes
```

### Windows

La versione per Windows non è ancora stata provata su un PC vero: se qualcosa non va, apri una segnalazione. Windows può
avvisare che l'autore è sconosciuto, perché il programma non è firmato.

## Come funziona

Il tema è un piccolo file, `theme.json`, nella cartella delle impostazioni di PalMix. Questo programma lo scrive, PalMix se
ne accorge e si ridisegna. Non tocca l'audio, i suoni o le altre impostazioni di PalMix e non usa la rete. La pagina di
PalMix sul telefono segue i colori, non la disposizione.

## Compilarlo

È scritto in Rust con [Slint](https://slint.dev). `cargo run --release` lo apre; `packaging/build.sh` crea i pacchetti
(servono podman, flatpak e il runtime Freedesktop 25.08).

## Licenza

[GPL-3.0](LICENSE), come PalMix. Le licenze delle librerie sono dentro ogni pacchetto.
