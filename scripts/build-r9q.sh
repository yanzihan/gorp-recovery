#!/bin/bash
# Build the r9q recovery image (GORP, B 方案).
#
# 基底是我们自己组的 hybrid:Fox 的 recovery.img 只换内核段,换成同一棵
# 5.4.305-openela-YanJiaMian 内核(带 KSU)编出来的 Image,ramdisk/dtbo/dtb
# 全部沿用 Fox。hybrid 的生成口径见 scripts/assemble-hybrid-r9q.py
# (一次性工具,按仓库约定入 .gitignore):
#   Fox kernel 48,222,720 -> ours 48,493,056 (+270,336)
#   内容占用 84,705,280 / 分区 100,663,296,余量 15,958,016,不需要 drop
#
# WLAN 是 Broadcom BCM4375,走 dhd。固件取自 A15 官方固件的 vendor 分区
# (super -> lpunpack -> debugfs /firmware):
#   bcmdhd_sta.bin_b1   -> system/etc/wifi/bcmdhd_sta.bin
#   bcmdhd_clm.blob     -> system/etc/wifi/bcmdhd_clm.blob
#   nvram.txt_1rh_es43_b1 -> system/etc/wifi/nvram_net.txt
#     (该文件首行写着 "#BCM4375 GS21_FE, MURATA 1RH_210603",
#      GS21_FE 即 Galaxy S21 FE,故 r9q 用 1rh 这一份,不是 SEMCO 的 CS01)
#   内核 CONFIG_BCMDHD_FW_PATH=/etc/wifi/bcmdhd_sta.bin、
#        CONFIG_BCMDHD_NVRAM_PATH=/etc/wifi/nvram_net.txt,recovery 里
#        /etc 指向 /system/etc,所以放进 system/etc/wifi 即可。
set -eu
C=/home/yanzihan/build2/gorp
X=$C/work/r9q
BASE=$X/base/hybrid.img
WLAN=$X/wlan
A16=/mnt/build2/android_kernel_samsung_sm8350-r9q-A16/src-g990b-a16/inner

[ -f "$BASE" ] || { echo "缺少 hybrid 基底: $BASE"; exit 1; }
[ -f "$WLAN/bcmdhd_sta.bin_b1" ] || { echo "缺少 bcmdhd_sta 固件"; exit 1; }

# dhd 无模块依赖(depends= 为空,cfg80211 已编进内核);snvm 是 eSE(k250a)
# 驱动,hermesd/weaver 读用户文件需要它,与本内核同树编出。补一份 modules.dep
# 让模块加载按名字能找到。
mkdir -p "$X/lib/modules"
printf 'dhd.ko:\nsnvm.ko:\n' > "$X/lib/modules/modules.dep"

# 编译产物 dhd.ko 带完整调试信息(45.9 MB),原厂同一模块只有 6.1 MB。
# 直接塞进 ramdisk 会让镜像超出 96 MiB 分区(实测超 6,561,792 字节),
# 所以先 --strip-debug:代码段合计不到 2.4 MB,剥掉的都是 DWARF,
# vermagic/name/depends 与 __versions 段都不动。strip 后 6,128,320 字节,
# 与原厂 6,122,976 基本一致。
KO=$X/lib/modules/dhd.ko
if [ ! -f "$KO" ] || [ "$(stat -c%s "$KO")" -gt 8000000 ]; then
  cp $A16/out/drivers/net/wireless/broadcom/bcmdhd_101_16/dhd.ko "$KO"
  "$A16/toolchains/gcc64/bin/aarch64-linux-android-strip" --strip-debug "$KO"
fi

SNVM=$A16/out/drivers/nfc/snvm/snvm.ko
[ -f "$SNVM" ] || { echo "缺少 snvm.ko: $SNVM"; exit 1; }

# 基底 ramdisk 里已带好 r9q 的 init.recovery.qcom.rc(补 soc 属性、去
# touch insmod、给 qseecom/ion 权限)与 key 服务用的库;这里不再覆盖。

# avbtool 1.2.0:build-model.sh 的默认路径已失效,这里显式指定
export AVB=/mnt/build2/b4q-chiclet/prebuilts/vendor_boot_unpack/aosp/avb/avbtool.v1.2.py

bash $C/scripts/build-model.sh r9q "$BASE" 100663296 \
  --add-file $KO=lib/modules/dhd.ko \
  --add-file $SNVM=lib/modules/snvm.ko \
  --add-file $X/lib/modules/modules.dep=lib/modules/modules.dep \
  --add-file $WLAN/bcmdhd_sta.bin_b1=system/etc/wifi/bcmdhd_sta.bin \
  --add-file $WLAN/bcmdhd_clm.blob=system/etc/wifi/bcmdhd_clm.blob \
  --add-file $WLAN/nvram_1rh.txt=system/etc/wifi/nvram_net.txt \
  "$@"
