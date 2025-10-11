set -ex

rm -rf build
rm -rf kme-kernel.iso
rm -rf target
cargo clean
cargo build --release
mkdir -p build/boot/grub
cp target/x86_64-unknown-none/release/kme-kernel build/boot/
cp grub/grub.cfg build/boot/grub/
grub-mkrescue -o kme-kernel.iso build
