#!/bin/bash
# Builds the Windows and Linux programs. Needs: rustc-1.97 cargo-1.97 rust-1.97-src gcc-mingw-w64-i686 musl-tools python3-cairocffi python3-pil
set -e; cd "$(dirname "$0")"; export RUSTC_BOOTSTRAP=1 PATH=/usr/lib/rust-1.97/bin:$PATH; mkdir -p out
one() { (cd desktop && cargo build --release --target $1 -Zbuild-std=core,alloc -Zbuild-std-features=); }
one x86_64-unknown-linux-musl
musl-gcc -static -s -Wl,--gc-sections -o out/combine-thesaurus desktop/target/x86_64-unknown-linux-musl/release/libdesktop.a
one i686-pc-windows-gnu
python3 icon.py out/icon.ico
i686-w64-mingw32-windres desktop/app.rc -O coff -o out/app.res
i686-w64-mingw32-gcc -static -s -mwindows -Wl,--gc-sections -Wl,--major-subsystem-version=6,--minor-subsystem-version=1 -o "out/Combine Thesaurus.exe" desktop/target/i686-pc-windows-gnu/release/libdesktop.a out/app.res -lkernel32 -luser32 -lgdi32 -ladvapi32 -lole32
ls -l out/combine-thesaurus "out/Combine Thesaurus.exe"
# the Linux download
rm -rf out/linux && mkdir -p out/linux/combine-thesaurus && cp out/combine-thesaurus desktop/install.sh LICENSE out/linux/combine-thesaurus/ && cat data/README.md licences/* > out/linux/combine-thesaurus/licences.txt
python3 icon.py out/linux/combine-thesaurus/icon.png
tar -C out/linux --owner=0 --group=0 -czf out/Combine-Thesaurus-Linux.tar.gz combine-thesaurus
cp "out/Combine Thesaurus.exe" out/Combine-Thesaurus-Windows.exe
