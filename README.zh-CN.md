![GORP Recovery](assets/hero.jpg)

# GORP

[English](README.md) | 简体中文

**GORP** — **Galaxy OneUI Recovery Project** —— 一个面向三星 Galaxy 手机的开源恢复模式，用 Rust 编写。整套界面按 One UI 9 绘制：页面、卡片、开关、滑条、日历与时间滚轮、锁屏、状态栏，全部按照一台真实 One UI 9 手机实测的尺寸、颜色与动效做出，看起来就像手机里的系统设置。

<p align="center">
  <img src="assets/1.0.0/home.png" width="26%" alt="首页">
  <img src="assets/1.0.0/settings-dark.png" width="26%" alt="深色模式的设置">
  <img src="assets/1.0.0/about.png" width="26%" alt="关于手机">
</p>

GORP 基于开源项目 [Skyward](https://github.com/kirklin/skyward)（作者 [Kirk Lin](https://github.com/kirklin)，一个面向小米/Redmi 手机的 Rust 恢复模式）改写：保留它的恢复模式骨架——解密、安装、在线更新、备份恢复、文件管理、终端、WLAN——把机型支持换成无槽位后缀（A-only）的三星 Galaxy 手机，并按 GPL-3.0-or-later 继续开源。

## 功能

### One UI 9 界面

![按 One UI 9 绘制的页面](assets/1.0.0/about.png)

每一页都按真实 One UI 9 手机逐项实测：行高、灰字、开关、设置日期与时间的弹层、颜色会流动的充电动画。浅色与深色主题；简体中文、繁体中文、英文。

### 解密

![用锁屏密码打开 data 分区](assets/1.0.0/decrypt.png)

加密的 data 分区用锁屏方式（图案 / PIN / 密码）直接解密，解开后整个会话可用。

### 安装

![从手机、电脑或 U 盘安装](assets/1.0.0/install.png)

ZIP 卡刷包与分区镜像可以从内部存储、U 盘或电脑（adb）安装。安装脚本自带 `7za` 与 `zstd`（刷 zstd 压缩的 super 所需）、流式 `unzip -p`、`avbctl` 与 `resetprop`（关验证启动、读写属性）。还支持直接刷写整包 super 镜像或 super 内的单个逻辑分区。

### 在线更新

![GORP 通过 WLAN 自更新](assets/1.0.0/updates.png)

GORP 会检查自己在 GitHub 的最新发布，通过 WLAN 下载本机型的新版本并写入 recovery 分区。

### 备份与恢复

![备份系统、应用与 IMEI](assets/1.0.0/backup.png)

分区可备份到内部存储或 U 盘（可压缩、可校验），并从备份还原。

### 文件管理

![管理手机上的文件](assets/1.0.0/files.png)

在手机与 U 盘之间复制、移动、重命名、删除文件，也可以编辑文本文件。

### 终端

![在手机上直接运行 root shell](assets/1.0.0/terminal.png)

带颜色的 root shell，用手机自己的键盘操作。

### 清除

![每一项都说明会清掉什么](assets/1.0.0/wipe.png)

数据、cache，或分别清除。在这里格式化过的 data 会当场建好文件系统，第一次开机内部存储就能用。

### 搜索

![输入几个字母就能找到功能](assets/1.0.0/search.png)

按名称、拼音或英文搜索功能和分区。

### 状态栏

![状态栏与它的设置](assets/1.0.0/status-bar.png)

状态栏有时钟、One UI 9 样式的电池、已连接的 WLAN 与实时网速、电池温度、解密锁——每一项都可以在设置里开关，重启后保留。

### 重启

重启到系统、恢复模式、下载模式（Odin）或关机。只保留三星手机支持的目标，会改写手机的目标用红色滑动条确认。

## 支持机型

| 机型 | 型号 | 代号 |
| --- | --- | --- |
| Galaxy S21 Ultra 5G | SM-G9980 | `p3q` |
| Galaxy Z Flip4 5G | SM-F7210 | `b4q` |
| Galaxy S20+ 5G | SM-G9860 | `y2q` |

三台都是 A-only 三星手机（分区不带 `_a/_b` 后缀）。每台都构建在自己的基底镜像上——S21 Ultra 与 S20+ 用对应机型的 OrangeFox recovery 镜像，Z Flip4 用「本机内核 + recovery ramdisk」的混合镜像——因为三星原厂 recovery 起不动第三方恢复模式。基底镜像发布在本仓库的 `base-images` release。

## 构建

recovery 主程序需要 `aarch64-linux-android` target 与 Android NDK：

```sh
scripts/build-aarch64.sh
```

用各机型的基底镜像与配置打整包镜像：

```sh
scripts/build-p3q.sh   # Galaxy S21 Ultra 5G
scripts/build-b4q.sh   # Galaxy Z Flip4 5G
scripts/build-y2q.sh   # Galaxy S20+ 5G
```

`gorp-preview` 在电脑上把页面渲染成 PNG（不需要手机）：每页完整长图、各种状态，以及触摸与动画的逐帧画面。`--lang` 按语言（如 `en-US`、`zh-TW`），`--size` 按机型代号：

```sh
cargo run --release -p gorp-preview -- target/preview --lang zh-CN --size p3q
```

名字以 `on_the_phone` 开头的测试会真实地建文件系统、挂载、写加密密钥，只有手机上能跑。用 adb 连着一部 data 已解密、跑着 GORP 的手机，逐个推送并在手机上运行。

## 许可

[GPL-3.0-or-later](LICENSE)

界面字体为 [Inter](https://rsms.me/inter/) 与 [Noto Sans SC](https://fonts.google.com/noto/specimen/Noto+Sans+SC)（SIL 开源字体许可证），终端字体为 Kirk Mono（许可见字体文件首页）。S20+ 镜像的内核为 YanJiaMian 基于三星公开内核源码的构建，遵循 GPL-2.0，源码见
[unica-kernel_samsung_sm8250-y2q](https://github.com/yanzihan/unica-kernel_samsung_sm8250-y2q)。
