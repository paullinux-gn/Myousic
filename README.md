# Vinyl

Simple adwaita music player, developed on [relm4](https://relm4.org/) and [gst-rs](https://gitlab.freedesktop.org/gstreamer/gstreamer-rs)

## Preview
![preview1](./images/preview1.png)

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

Add flathub repository userwide:

```sh
flatpak remote-add --if-not-exists --user flathub https://dl.flathub.org/repo/flathub.flatpakrepo
```

If you don't want to add flathub userwide instead of next steps use:

```sh
# Won't install dependencies automatically!
flatpak-builder --force-clean --user --repo=repo --install builddir page.codeberg.M23Snezhok.Vinyl.json
```

```sh
# Won't install dependencies automatically!
# Using builder from flatpak
flatpak run org.flatpak.Builder --force-clean --user --repo=repo --install -- builddir page.codeberg.M23Snezhok.Vinyl.json
```

Then run:

```sh
flatpak-builder --force-clean --user --install-deps-from=flathub --repo=repo --install builddir page.codeberg.M23Snezhok.Vinyl.json
```

```sh
# Using builder from flatpak
flatpak run org.flatpak.Builder --force-clean --user --install-deps-from=flathub --repo=repo --install -- builddir page.codeberg.M23Snezhok.Vinyl.json
```

After build run:

```sh
flatpak run --log-session-bus page.codeberg.M23Snezhok.Vinyl
```

If you want to test local changes with flatpak build use .Devel manifest

## License
Licensed under
* GNU General Public License, Version 3 ([LISENCE-GPL3.0](https://codeberg.org/M23Snezhok/Vinyl/src/branch/main/LICENSE) or https://opensource.org/license/gpl-3-0)

**Feedback and contributions are highly appreciated!**

## Special Thanks
[Developers](https://github.com/Relm4/Relm4/graphs/contributors) and [Maintainer](https://github.com/AaronErhardt) of GUI library for gtk4, [relm4](https://relm4.org/)
