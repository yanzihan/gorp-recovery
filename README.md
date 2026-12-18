<h1 align="center">
  <img loading="lazy" src="assets/hero.jpg"/>
</h1>

<p align="center">
  <a href="https://github.com/yanzihan/gorp-recovery/blob/main/LICENSE"><img loading="lazy" src="https://img.shields.io/github/license/yanzihan/gorp-recovery?style=for-the-badge&logo=github"/></a>
  <a href="https://github.com/yanzihan/gorp-recovery/commits/main"><img loading="lazy" src="https://img.shields.io/github/last-commit/yanzihan/gorp-recovery/main?style=for-the-badge"/></a>
  <a href="https://github.com/yanzihan/gorp-recovery/stargazers"><img loading="lazy" src="https://img.shields.io/github/stars/yanzihan/gorp-recovery?style=for-the-badge"/></a>
  <a href="https://github.com/yanzihan/gorp-recovery/releases"><img loading="lazy" src="https://img.shields.io/github/v/release/yanzihan/gorp-recovery?style=for-the-badge"/></a>
</p>

<p align="center">English | <a href="README.zh-CN.md">简体中文</a></p>

<p align="center"><b>GORP</b> — <b>Galaxy Oneui Recovery Project</b> — an open-source recovery for Samsung Galaxy phones, written in Rust, with its whole interface drawn after One UI 9.</p>

# What is GORP?

GORP is a recovery for A-only Samsung Galaxy phones, whose partitions carry no slot suffix. Every page is drawn by the program, at the sizes, colours and motions measured item by item on a phone running One UI 9: the rows, the cards, the switches, the sliders, the sheets the date and time set themselves in, the lock screen, the status bar. There is no TWRP theme inside it — the interface is the program itself.

GORP is a rewrite of the open-source [Skyward](https://github.com/kirklin/skyward) — by [Kirk Lin](https://github.com/kirklin), a recovery written from scratch in Rust for Xiaomi and Redmi phones — keeping its recovery backbone: decryption, installing, online updates, backup and restore, file management, the terminal, WLAN; and turning its device support to Samsung's A-only models, leaving out dual boot and the parts these devices do not use.

It continues to be open source under the same terms, [GPL-3.0-or-later](LICENSE).

# Features

### Core features:
- A heavily customised One UI 9 interface
- One UI 9 light and dark themes
- One UI 9 charging animation
- One UI 9 lock screen unlocking
- One UI 9 lock screen wallpapers
- One UI 9 status bar icons
- Simplified Chinese, Traditional Chinese and English
- data decryption
- ZIP packages and partition images installed from internal storage, a USB drive or a computer over adb
- A super image, or single logical partitions inside it, written straight from an image
- OTA updates over WLAN
- Partition backup and restore, compressed and verified
- File manager: copy, move, rename, delete, and text editing
- A root shell with colour
- Wiping data and cache, with the file system made on the spot
- Search by name, pinyin or English
- Status bar icon switches
- Reboot to the system, to recovery, to download mode (Odin) or off

### What GORP brings over the stock recovery:
- Every page drawn by the program, with no theme engine
- One UI 9's own date and time sheets, calendar and wheels
- A lock screen with its wallpaper, clock and flashlight
- Device information read from the phone itself — model, serial number, system, baseband, build number, security patch
- A charging bar whose colours flow, which reads the charger's power and says it

# Supported devices

| Device | Model | Codename |
| --- | --- | --- |
| Galaxy S21 Ultra 5G | SM-G9980 | `p3q` |
| Galaxy Z Flip4 5G | SM-F7210 | `b4q` |
| Galaxy S20+ 5G | SM-G9860 | `y2q` |
| Galaxy S21 FE 5G | SM-G9900 | `r9q` |

All four are A-only Samsung phones: no partition carries a slot suffix. All four are built on hybrid images with self-compiled kernels, published as the `base-images` release of this repository.

# Building

The recovery binary needs the `aarch64-linux-android` target and the Android NDK:

```sh
scripts/build-aarch64.sh
```

The image for a phone is packed from its base image and configuration:

```sh
scripts/build-p3q.sh   # Galaxy S21 Ultra 5G
scripts/build-b4q.sh   # Galaxy Z Flip4 5G
scripts/build-y2q.sh   # Galaxy S20+ 5G
scripts/build-r9q.sh   # Galaxy S21 FE 5G
```

`gorp-preview` draws the pages on the computer, as PNG files, without a phone: each page whole, as a long screenshot shows it, in the states it can be in, and the screen at moments of touches and motion. `--lang` picks the language by a locale such as `en-US` or `zh-TW`, `--size` the phone by its codename:

```sh
cargo run --release -p gorp-preview -- target/preview --lang en-US --size p3q
```

The tests whose names start with `on_the_phone` make file systems, mount them and set encryption keys, which only a phone does. With a phone in GORP attached over adb, its data partition open, each test program is pushed to the phone and run there, one test at a time.

# Licensing

This project is released under the [GNU General Public License, version 3 or later](LICENSE). External components are distributed under their own licenses, for example:

- [Inter](https://rsms.me/inter/) and [Noto Sans SC](https://fonts.google.com/noto/specimen/Noto+Sans+SC), the interface's fonts, under the [SIL Open Font License](https://openfontlicense.org)
- Kirk Mono, the terminal's font, its license written on the font file's first page
- The kernels of all four images, each built from the kernel sources Samsung publishes, under [GPL-2.0](https://www.gnu.org/licenses/old-licenses/gpl-2.0.html):
  - S21 Ultra (p3q): [android_kernel_samsung_sm8350-p3q](https://github.com/yanzihan/android_kernel_samsung_sm8350-p3q)
  - Z Flip4 (b4q): [android_kernel_samsung_sm8475](https://github.com/yanzihan/android_kernel_samsung_sm8475) and [android_kernel_samsung_b4q](https://github.com/yanzihan/android_kernel_samsung_b4q)
  - S20+ (y2q): [not_samsung.sm8250-4.19](https://github.com/yanzihan/not_samsung.sm8250-4.19)
  - S21 FE (r9q): [android_kernel_samsung_sm8350-r9q](https://github.com/yanzihan/android_kernel_samsung_sm8350-r9q)

# Credits

A special thanks goes to:

- **[Kirk Lin](https://github.com/kirklin)** — [Skyward](https://github.com/kirklin/skyward), which this project is a rewrite of
- *Every tester who flashed every build on their own phone ❤️*
