# Myouzic

Myouzic is a local music player for GNOME, built with GTK 4 and Libadwaita. Browse your playlist alongside the player and switch between album artwork and synchronized lyrics. It is a fork of Vinyl, the music-player, with enhanced features.

- Adjust playlist text and cover sizes, sidebar opacity and blur, and scrolling beneath the toolbar.
- Choose System, Light, Dark, or Dark and Light. Dark and Light pairs a dark player sidebar with a light playlist. Myouzic uses a red accent in all modes.
- View synchronized lyrics beneath the album cover. The current line stays centered, with incoming and outgoing lines fading as they scroll. A red audio spectrum reacts to the music behind the Player and Lyrics buttons.
- Myouzic uses embedded lyrics and local lyric files first. It automatically looks up missing lyrics through LRCLIB and NetEase, with Lyrics.ovh as a fallback. Title, artist, and recording length help match different artist credits. Downloaded lyrics and covers are cached for offline playback.
- Pick up where you left off with automatic playlist restore. The folder name appears above the playlist.
- Seek with a waveform generated from the track’s audio. Played bars are red.

## Screenshots

### Dark and Light

![Dark player sidebar beside a light two-column playlist](images/myouzic-dark-and-light.png)

### Dark

![Dark player sidebar and dark two-column playlist](images/myouzic-dark.png)

### Light

![Light player sidebar and light two-column playlist](images/myouzic-light.png)

## Install

Download the x86-64 Flatpak and its checksum from [GitHub Releases](https://github.com/paullinux-gn/Myouzic/releases). Install the bundle with:

```sh
flatpak install --user ./Myouzic-1.0.6-x86_64.flatpak
flatpak run io.github.paullinux_gn.Myouzic
```

The bundle uses the GNOME 51 runtime from Flathub.

## Build from source

A native build requires Rust, GTK 4, Libadwaita and GStreamer development packages. Run `cargo build --locked` from the checkout. The Flatpak can be built with `flatpak-builder builddir io.github.paullinux_gn.Myouzic.json` using the GNOME 51 SDK and its Rust extension.

Myouzic is based on [Vinyl by Mikhail Kostin and contributors](https://codeberg.org/M23Snezhok/Vinyl) and is licensed under GPL-3.0-or-later.
