# Myouzic

Myouzic is a local music player for GNOME, built with GTK 4 and Libadwaita. It pairs a responsive playlist with a sidebar for playback and synchronized lyrics. Use the icon buttons above the shared album cover to switch views.

## Features

- **Waveform seeking.** Click or drag the waveform generated from the track’s audio. Red bars show the played portion, and bar heights reflect changes in loudness.
- **Synchronized lyrics.** The current line stays centered under the album cover. Incoming lines fade in from below, and lines fade faster after they pass the highlight. Click a timed line to seek.
- **Automatic lyrics lookup.** Myouzic checks embedded lyrics and local lyric files first, then searches LRCLIB and NetEase in parallel with Lyrics.ovh as a fallback. Matching accounts for artist credit differences and diacritics. Lyrics and cover art downloaded online are cached for offline playback.
- **Audio-reactive spectrum.** Red bars respond to the music behind the playback controls and the Player and Lyrics buttons.
- **Playlist restore.** Startup opens the previous playlist automatically. The music folder name appears above the playlist.
- **Appearance controls.** Choose System, Light, Dark, or Dark and Light. Adjust sidebar opacity and blur, playlist text and cover sizes, and scrolling beneath the toolbar.

## Screenshots

### Player in Dark and Light mode

![Dark player sidebar with red waveform seeking beside a light three-column playlist](images/myouzic-dark-and-light.png)

### Synchronized lyrics in Dark mode

![Album artwork above centered, highlighted lyrics with a red spectrum beneath the playback controls](images/myouzic-dark.png)

### Synchronized lyrics in Light mode

![Light lyrics sidebar with blurred background, fading lyrics, and a red audio spectrum beside the playlist](images/myouzic-light.png)

## Install

Download the x86-64 Flatpak and its checksum from [GitHub Releases](https://github.com/paullinux-gn/Myouzic/releases). Install the bundle with:

```sh
flatpak install --user ./Myouzic-1.0.7-x86_64.flatpak
flatpak run io.github.paullinux_gn.Myouzic
```

The bundle uses the GNOME 51 runtime from Flathub.

## Build from source

A native build requires Rust, GTK 4, Libadwaita and GStreamer development packages. Run `cargo build --locked` from the checkout. The Flatpak can be built with `flatpak-builder builddir io.github.paullinux_gn.Myouzic.json` using the GNOME 51 SDK and its Rust extension.

Myouzic is based on [Vinyl by Mikhail Kostin and contributors](https://codeberg.org/M23Snezhok/Vinyl) and is licensed under GPL-3.0-or-later.
