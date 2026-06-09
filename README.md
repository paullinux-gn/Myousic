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

## Run
Firstly, run require rust, gtk4, libadwaita, gstreamer and you're favorite Linux distribution
* [Install rust](https://rust-lang.org/tools/install/)
* [Install gtk4](https://www.gtk.org/)
* Install libadwaita
* [Install gstreamer](https://gstreamer.freedesktop.org/documentation/installing/on-linux.html?gi-language=c)

Secondly,

```sh
cargo run --release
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