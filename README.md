# Myousic

Myousic is a GTK and Libadwaita music player for local audio. It includes a customizable sidebar, a scalable playlist, online cover art and synchronized lyrics. Downloaded covers and lyrics are cached for offline playback.

## Install

Download the x86-64 Flatpak and its checksum from [GitHub Releases](https://github.com/paullinux-gn/Myousic/releases). Install the bundle with:

```sh
flatpak install --user ./Myousic-1.0.1-x86_64.flatpak
flatpak run io.github.paullinux_gn.Myousic
```

The bundle uses the GNOME 51 runtime from Flathub.

## Build from source

A native build requires Rust, GTK 4, Libadwaita and GStreamer development packages. Run `cargo build --locked` from the checkout. The Flatpak can be built with `flatpak-builder builddir io.github.paullinux_gn.Myousic.json` using the GNOME 51 SDK and its Rust extension.

Myousic is based on [Vinyl by Mikhail Kostin and contributors](https://codeberg.org/M23Snezhok/Vinyl) and is licensed under GPL-3.0-or-later.
