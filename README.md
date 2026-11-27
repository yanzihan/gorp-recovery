![GORP Recovery](assets/hero.jpg)

# GORP

English | [简体中文](README.zh-CN.md)

**GORP** — **Galaxy OneUI Recovery Project** — is a recovery for Samsung Galaxy
phones, written in Rust. Its interface is drawn after One UI 9: pages, cards,
switches, sliders, the calendar and time wheels, the lock screen and the status
bar are laid out at the sizes, colours and motions measured from a phone running
One UI 9, so that it reads like the phone's own Settings.

<p align="center">
  <img src="assets/1.0.0/home.png" width="26%" alt="Home">
  <img src="assets/1.0.0/settings-dark.png" width="26%" alt="Settings in dark mode">
  <img src="assets/1.0.0/about.png" width="26%" alt="About phone">
</p>

GORP is a rewrite of [Kirk Lin](https://github.com/kirklin)'s
[Skyward](https://github.com/kirklin/skyward), an Android recovery written from
scratch for Xiaomi and Redmi phones. GORP keeps Skyward's backbone — decryption,
installs, online updates, backup and restore, file management, the terminal,
WLAN — and turns it to Samsung Galaxy phones whose partitions carry no slot
suffix, leaving out what those do not use. It is released under the same terms,
[GPL-3.0-or-later](LICENSE).

## Features

### One UI 9's interface

![The pages, drawn after One UI 9](assets/1.0.0/about.png)

Every page is measured against a phone running One UI 9: the row heights, the
grey of the subtitles, the switches, the sheets the date and time set themselves
in, the charging bar whose colours drift. Light and dark themes; Simplified
Chinese, Traditional Chinese and English.

### Decryption

![Open the data partition with the screen lock](assets/1.0.0/decrypt.png)

The data partition opens with the screen lock — pattern, PIN or password — on
phones whose system encrypts it, and stays open for the session.

### Installing

![Packages from the phone, a computer or a USB drive](assets/1.0.0/install.png)

ZIP packages and partition images install from internal storage, a USB drive or
a computer over adb. Scripts get `7za` and `zstd`, which ROMs with a super image
compressed by zstd use to flash it, an `unzip` whose `-p` streams the image as it
reads it, `avbctl` and `resetprop`, to turn off verified boot's checks and to
read and set properties. A whole super image, or the logical partitions inside
it, can be written straight from an image pushed over the cable.

### Online updates

![GORP updates itself over Wi-Fi](assets/1.0.0/updates.png)

GORP checks its own releases on GitHub and writes the build for the phone into
the recovery partition over Wi-Fi.

### Backup and restore

![Back up the system, apps and IMEI](assets/1.0.0/backup.png)

Partitions are backed up to internal storage or a USB drive, compressed and
verified, and restored from there.

### File manager

![Manage the phone's files](assets/1.0.0/files.png)

Copy, move, rename and delete files on the phone and on a USB drive, and edit
text files.

### Terminal

![Run a root shell on the phone](assets/1.0.0/terminal.png)

A root shell with the colours a terminal expects, worked from the phone's
keyboard.

### Wiping

![Every choice says what it wipes](assets/1.0.0/wipe.png)

Data, cache, or each of them on its own. A data partition wiped here is made
into a working file system at once, so internal storage is there the first time
the phone starts.

### Search

![Type a few letters to find a feature](assets/1.0.0/search.png)

Features and partitions are found by their names, by pinyin, or by English.

### Status bar

![The bar, with the settings it keeps](assets/1.0.0/status-bar.png)

The bar carries the clock, the battery as One UI 9 draws it, the network joined
and how fast data goes over it, the battery's temperature, and the data
partition's lock — each shown or hidden as the settings keep, and kept from one
start to the next.

### Reboot

Reboot to the system, to recovery, to download mode (Odin), or off. The targets
a Samsung phone asks for, with the swipe to confirm dyed for the ones that
rewrite the phone.

## Supported devices

| Device | Model | Codename |
| --- | --- | --- |
| Galaxy S21 Ultra 5G | SM-G9980 | `p3q` |
| Galaxy Z Flip4 5G | SM-F7210 | `b4q` |
| Galaxy S20+ 5G | SM-G9860 | `y2q` |

All three are A-only Samsung phones: no partition carries a slot suffix. Each is
built on a recovery image made for it — the S21 Ultra and the S20+ on OrangeFox
recovery images for their stock vendors, the Z Flip4 on a hybrid of the phone's
own kernel with a recovery ramdisk — because a Samsung stock recovery does not
start a third-party one. The base images are published as the `base-images`
release of this repository.

## Building

The recovery binary needs the `aarch64-linux-android` target and the Android NDK:

```sh
scripts/build-aarch64.sh
```

The image for a phone is packed from its base image and configuration:

```sh
scripts/build-p3q.sh   # Galaxy S21 Ultra 5G
scripts/build-b4q.sh   # Galaxy Z Flip4 5G
scripts/build-y2q.sh   # Galaxy S20+ 5G
```

`gorp-preview` draws the pages on the computer, as PNG files, without a phone:
each page whole, as a long screenshot shows it, in the states it can be in, and
the screen at moments of touches and motion. `--lang` picks the language by a
locale such as `en-US` or `zh-TW`, `--size` the phone by its codename:

```sh
cargo run --release -p gorp-preview -- target/preview --lang en-US --size p3q
```

The tests whose names start with `on_the_phone` make file systems, mount them
and set encryption keys, which only a phone does. With a phone in GORP attached
over adb, its data partition open, each test program is pushed to the phone and
run there, one test at a time.

## Licence

[GPL-3.0-or-later](LICENSE)

The interface is set in [Inter](https://rsms.me/inter/) and
[Noto Sans SC](https://fonts.google.com/noto/specimen/Noto+Sans+SC), both under
the SIL Open Font License, and in Kirk Mono for the terminal, whose licence
names its authors on its first page. The kernel of the S20+'s image is
YanJiaMian's build of the kernel Samsung publishes for the phone, under
GPL-2.0; its source is at
[unica-kernel_samsung_sm8250-y2q](https://github.com/yanzihan/unica-kernel_samsung_sm8250-y2q).
