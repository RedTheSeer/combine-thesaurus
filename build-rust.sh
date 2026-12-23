#!/bin/bash
# Builds libcombine.so for 64-bit and 32-bit ARM phones. stub.c only tells the linker which names Android's own libc provides.
set -e; cd "$(dirname "$0")"; H=$PWD; export RUSTC_BOOTSTRAP=1 PATH=/usr/lib/rust-1.97/bin:$PATH
for t in aarch64-linux-android:arm64-v8a:aarch64-linux-android armv7-linux-androideabi:armeabi-v7a:armv7a-linux-androideabi; do
  IFS=: read rt abi ct <<<$t; mkdir -p stub/$abi app/lib/$abi
  clang --target=$ct -fuse-ld=lld -shared -nostdlib -fno-builtin -Wl,-soname,libc.so stub.c -o stub/$abi/libc.so
  U=$(echo $rt | tr a-z- A-Z_)
  printf '#!/bin/sh\nargs=""; for a in "$@"; do case "$a" in -ldl|-llog|-lgcc|-lunwind) ;; *) args="$args $a";; esac; done\nexec clang --target=%s -fuse-ld=lld -nostdlib -L%s/stub/%s $args\n' $ct $H $abi > stub/$abi/clang.sh; chmod +x stub/$abi/clang.sh
  export CARGO_TARGET_${U}_LINKER=$H/stub/$abi/clang.sh CARGO_TARGET_${U}_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,--no-undefined"
  (cd rs && cargo rustc --release --lib --crate-type cdylib --target $rt -Zbuild-std=core,alloc -Zbuild-std-features=)
  cp rs/target/$rt/release/libcombine.so app/lib/$abi/
done
