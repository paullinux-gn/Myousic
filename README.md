<div align="center">
<h1 align="center">Vinyl</h1>

<img 
    src="./data/hicolor/scalable/apps/page.codeberg.M23Snezhok.Vinyl.svg" 
    width="150" 
    height="150" 
    alt="Vinyl logo" 
/>

[![Forks][forks-shield]][forks-url]
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![License][license-shield]][license-url]
[![Downloads][downloads-shield]][downloads-url]
[![Version][version-shield]][version-url]

[license-shield]: https://img.shields.io/badge/license-gpl3%20or%20later-brightgreen?style=for-the-badge&color=F2E6C1&logo=codeberg&logoColor=white
[license-url]: https://codeberg.org/M23Snezhok/Vinyl/src/branch/main/LICENSE
[stars-shield]: https://img.shields.io/gitea/stars/M23Snezhok/Vinyl?gitea_url=https://codeberg.org&style=for-the-badge&color=F2E6C1&logo=codeberg&logoColor=white
[stars-url]: https://codeberg.org/M23Snezhok/Vinyl/stars
[forks-shield]: https://img.shields.io/gitea/forks/M23Snezhok/Vinyl?gitea_url=https://codeberg.org&style=for-the-badge&color=F2E6C1&logo=codeberg&logoColor=white
[forks-url]: https://codeberg.org/M23Snezhok/Vinyl/forks
[issues-shield]: https://img.shields.io/gitea/issues/open/M23Snezhok/Vinyl?gitea_url=https://codeberg.org&style=for-the-badge&color=F2E6C1&logo=codeberg&logoColor=white
[issues-url]: https://codeberg.org/M23Snezhok/Vinyl/issues
[downloads-shield]: https://img.shields.io/flathub/downloads/page.codeberg.M23Snezhok.Vinyl?style=for-the-badge&color=F2E6C1&logo=flathub
[downloads-url]: https://flathub.org/apps/page.codeberg.M23Snezhok.Vinyl
[version-shield]: https://img.shields.io/flathub/v/page.codeberg.M23Snezhok.Vinyl?style=for-the-badge&color=F2E6C1&logo=flathub&logoColor=white
[version-url]: https://flathub.org/apps/page.codeberg.M23Snezhok.Vinyl

Simple adwaita music player, developed on [relm4](https://relm4.org/) and [gst-rs](https://gitlab.freedesktop.org/gstreamer/gstreamer-rs)

Vinyl inspired by another music player, [Amberol](https://gitlab.gnome.org/World/amberol). In other words, it just plays music. Nothing superfluous.

One of the most important aim of Vinyl is a simple codebase that does not lag behind or overtake [Amberol](https://gitlab.gnome.org/World/amberol) in functionality. Relm4 and GstPlayApi are responsible for this.

<a href="https://flathub.org/apps/page.codeberg.M23Snezhok.Vinyl">
<img src="https://flathub.org/assets/badges/flathub-badge-en.png" width="200"/></a>

![preview1](./images/preview1.png)
![preview2](./images/preview2.png)
![preview3](./images/preview3.png)
![preview4](./images/preview4.png)
</div>

## Installation

### Flathub
Currently Vinyl official supports on [Flathub](https://flathub.org/en/apps/page.codeberg.M23Snezhok.Vinyl)

First of all you need configure Flathub for you're Linux distribution, you can to it [here](https://flathub.org/en/setup)

Then
```sh
flatpak install flathub page.codeberg.M23Snezhok.Vinyl
```

### Void Linux
For Void Linux users Vinyl also distributes on Community-driven repository [blackhole-vl](https://github.com/Event-Horizon-VL/blackhole-vl)

First of all you need configure blackhole-vl, you can to it [here](https://github.com/Event-Horizon-VL/blackhole-vl#installation)

Then
```sh
sudo xbps-install -S vinyl-player
```


## Build
Firstly, build require rust, gtk4, libadwaita, gstreamer and you're favorite Linux distribution
* [Install rust](https://rust-lang.org/tools/install/)
* [Install gtk4](https://www.gtk.org/)
* Install libadwaita
* [Install gstreamer](https://gstreamer.freedesktop.org/documentation/installing/on-linux.html?gi-language=c)

### Fedora/RHEL
```sh
sudo dnf in gtk4-devel libadwaita-devel graphene-devel cargogstreamer1-devel gstreamer1-plugins-base-tools gstreamer1-plugins-base-devel gstreamer1-plugins-good gstreamer1-plugins-good-extras gstreamer1-plugins-ugly-free gstreamer1-plugins-bad-free gstreamer1-plugins-bad-free-devel gstreamer1-plugins-bad-free-extras
```


### Void Linux
```sh
sudo xbps-install -S gtk4-devel libadwaita-devel gstreamer1-devel pkg-config glib-devel cargo
```

### Arch Linux
```sh
sudo pacman -S libadwaita gst-plugins-base gst-plugins-good rust
```

After depedencies downloaded, you need run this command:
```bash
cargo build --release
```

## Build with flatpak
> [!IMPORTANT]
> If you want to test local changes with flatpak build use .Devel manifest 
> (page.codeberg.M23Snezhok.Vinyl.Devel.json instead of page.codeberg.M23Snezhok.Vinyl.json)

Install flatpak-builder from your repository or from flathub:

```sh
# Flathub
# If you don't have flathub set up see https://flathub.org/en/setup
flatpak install flathub org.flatpak.Builder
```

```sh
# Fedora/RHEL
sudo dnf install flatpak-builder
```

### First method
Add flathub repository userwide:

```sh
flatpak remote-add --if-not-exists --user flathub https://dl.flathub.org/repo/flathub.flatpakrepo
```

Then run:

```sh
flatpak-builder --force-clean --user --install-deps-from=flathub --repo=repo --install builddir page.codeberg.M23Snezhok.Vinyl.json
```

```sh
# Using builder from flatpak
flatpak run org.flatpak.Builder --force-clean --user --install-deps-from=flathub --repo=repo --install -- builddir page.codeberg.M23Snezhok.Vinyl.json
```

### Second method
If you don't want to add flathub userwide, you need to follow next steps:

```sh
# Won't install dependencies automatically!
flatpak-builder --force-clean --user --repo=repo --install builddir page.codeberg.M23Snezhok.Vinyl.json
```

```sh
# Won't install dependencies automatically!
# Using builder from flatpak
flatpak run org.flatpak.Builder --force-clean --user --repo=repo --install -- builddir page.codeberg.M23Snezhok.Vinyl.json
```

After build run:

```sh
flatpak run page.codeberg.M23Snezhok.Vinyl
```

## Code of Conduct
The project follows the [GNOME Code of Conduct](https://conduct.gnome.org/). 

## License
Licensed under 
* GNU General Public License, Version 3 or later ([LISENCE-GPL3.0](https://codeberg.org/M23Snezhok/Vinyl/src/branch/main/LICENSE) or https://opensource.org/license/gpl-3-0)

**Feedback and contributions are highly appreciated!**

## Special Thanks
- [Developers](https://github.com/Relm4/Relm4/graphs/contributors) and [Maintainer](https://github.com/AaronErhardt) of GUI library for gtk4, [relm4](https://relm4.org/)

- [grinka](https://codeberg.org/grinka) - The first logo designer and helper with a flatpak build. Thanks you a lot friend.

- [Jakub Steiner](https://gitlab.gnome.org/jimmac) - Original concept and sketches for a new icon.

- [gnoman](https://gitlab.gnome.org/gnoman) - Final logo design and artwork.

- [mondstern](https://codeberg.org/mondstern) - Huge help in translation into many languages.

- [Nizarjh](https://github.com/Nizarjh) - Maintainer of the Vinyl Void Linux package.