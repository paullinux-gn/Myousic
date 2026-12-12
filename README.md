# Myouzic

Myouzic is a local music player for GNOME, built with GTK 4 and Libadwaita. It pairs a responsive playlist with a sidebar for playback and synchronized lyrics. Use the icon buttons above the shared album cover to switch views.

## Features

- **Player and Lyrics views.** Switch using the icon buttons above the shared album cover. The cover and sidebar layout stay in place as you switch views or tracks.
- **Waveform seeking.** Click or drag the waveform to seek. Its bars reflect changes in the track’s loudness, and red shows how much you’ve played. Playback and volume, shuffle, and repeat controls sit in rounded panels at the bottom of the Player view.
- **Synchronized lyrics.** The active line stays centered under the cover. Incoming lines fade in from below, and passed lines fade out faster. Timing keeps fractional seconds, including when you click a timed line to seek.
- **Automatic lyrics and cover art.** Myouzic checks embedded lyrics and local lyric files first. It searches LRCLIB and NetEase in parallel for missing lyrics, with Lyrics.ovh as a fallback. Matching accounts for artist credit differences and diacritics. Downloaded lyrics and artwork are cached for offline playback.
- **Audio-reactive spectrum.** Red bars respond to the music behind the compact playback controls at the bottom of the Lyrics view.
- **Playlist restore.** Startup reopens the previous playlist, and the music folder name appears above it.
- **Appearance controls.** Choose System, Light, Dark, or Dark and Light. Adjust sidebar opacity and blur, playlist text and cover sizes, and scrolling beneath the toolbar.

## Screenshots

### Player in Dark and Light mode

![Dark sidebar with a waveform and rounded playback controls beside a light three-column playlist](images/myouzic-dark-and-light.png)

### Synchronized lyrics in Dark mode

![Centered, highlighted lyrics beneath the album cover, with a red audio spectrum behind the bottom controls](images/myouzic-dark.png)

### Interface settings in Light mode

![Interface dialog showing appearance modes, playlist sizing, and sidebar blur controls](images/myouzic-light.png)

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
