#!/bin/bash
# 打 y2q 的 GORP 镜像: Fox 基底 + GORP + 按 y2q 分区大小签名
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
C=/home/yanzihan/build2/gorp
AVB=/home/yanzihan/android/fox_16.0/external/avb/avbtool.py
KEYS=$C/work/avb-keys
PART=82694144   # BOARD_RECOVERYIMAGE_PARTITION_SIZE

# 输出名 GORP_<Cargo.toml 里的版本>-y2q.后缀;再编加 _01、_02
mkdir -p "$C/target"
VER=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$C/Cargo.toml" | head -1)
BASE="GORP_${VER}-y2q"
N=0
while :; do
  TAG=''
  [ "$N" -gt 0 ] && TAG=$(printf -- '_%02d' "$N")
  if [ ! -e "$C/target/$BASE$TAG.img" ] && [ ! -e "$C/target/$BASE$TAG.tar.md5" ]; then
    break
  fi
  N=$((N + 1))
done
OUT="$C/target/$BASE$TAG"

# 锁屏壁纸五张随包走;关于手机的机型图 resources/devices/y2q.png 有就带上
PACK=()
for w in "$C/resources/wallpapers/"*.JPG; do
  PACK+=(--add-file "$w=gorp/wallpapers/$(basename "$w")")
done
if [ -f "$C/resources/devices/y2q.png" ]; then
  PACK+=(--add-file "$C/resources/devices/y2q.png=gorp/device.png")
fi

# work/y2q/recovery.img 是 y2q 的基底：Fox 基底的 ramdisk/dtbo/dtb + YanJiaMian
# 定制内核(4.19.325-YanJiaMian+，取自 ArtisanROM 的 y2q 预编译 boot.img，gzip
# 22.3MB)。和 p3q/b4q 的基底一样，它随 base-images release 下发，不进 git
# (仓库里只有脚本；内核源码见 README 的 GPL 说明)。
$C/target/release/gorp-pack recovery --stock $C/work/y2q/recovery.img \
  --binary $C/target/aarch64-linux-android/release/gorp \
  --config $C/devices/y2q.toml --font $C/resources/fonts/InterVF.ttf --font-cjk $C/resources/fonts/NotoSansSCVF.ttf \
  --font-license $C/resources/fonts/Inter-OFL.txt --font-cjk-license $C/resources/fonts/NotoSansSC-OFL.txt \
  --mono $C/resources/fonts/KirkMono-Regular.ttf --mono-license $C/resources/fonts/KirkMono-OFL.txt \
  --third-party --no-mtp --partition-size "$PART" "${PACK[@]}" --out $C/work/y2q/base.img | tail -1

# 去掉打包器按基底大小写的 footer,取它自己记录的镜像长度
python3 - "$C/work/y2q/base.img" "$C/work/y2q/raw.img" <<'PY'
import struct, sys
d = open(sys.argv[1], 'rb').read()
if d[-64:-60] != b'AVBf':
    sys.exit('基底尾部没有 AVBf')
n = struct.unpack('>Q', d[-52:-44])[0]
open(sys.argv[2], 'wb').write(d[:n])
print(f'content {n} bytes')
PY

python3 "$AVB" add_hash_footer --image "$C/work/y2q/raw.img" \
  --partition_size "$PART" --partition_name recovery \
  --algorithm SHA256_RSA4096 --key "$KEYS/gorp-4096.pem" \
  --salt "$(printf '68%.0s' {1..32})" --internal_release_string gorp-pack >/dev/null
mv "$C/work/y2q/raw.img" "$OUT.img"

cd "$C/target"
cp "$OUT.img" recovery.img
# odin4 不认 md5 行里的绝对路径:名字要和 tar 一样,只用文件名
TAR=$(basename "$OUT.tar")
tar cf "$TAR" recovery.img
md5sum -t "$TAR" >> "$TAR"
mv "$TAR" "$TAR.md5"
rm -f recovery.img
ls -la "$OUT.img" "$OUT.tar.md5"
