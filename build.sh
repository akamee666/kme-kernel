set -e  # Exit on error

# Build the kernel first!
cargo clean
cargo build --target x86_64-unknown-none

# Download the latest Limine binary release for the 10.x branch.
if [ ! -d "limine" ]; then
    git clone https://codeberg.org/Limine/Limine.git limine --branch=v10.x-binary --depth=1
fi

# Build "limine" utility.
make -C limine

# Create a directory which will be our ISO root.
mkdir -p iso_root
mkdir -p iso_root/boot
mkdir -p iso_root/boot/limine
mkdir -p iso_root/EFI/BOOT

cp target/x86_64-unknown-none/debug/kme-kernel iso_root/boot/kernel.elf
cp -v limine.conf limine/limine-bios.sys limine/limine-bios-cd.bin \
      limine/limine-uefi-cd.bin iso_root/boot/limine/
cp -v limine/BOOTX64.EFI iso_root/EFI/BOOT/
cp -v limine/BOOTIA32.EFI iso_root/EFI/BOOT/
cp -v limine.conf iso_root/limine.conf

# Create the bootable ISO.
xorriso -as mkisofs -R -r -J -b boot/limine/limine-bios-cd.bin \
        -no-emul-boot -boot-load-size 4 -boot-info-table -hfsplus \
        -apm-block-size 2048 --efi-boot boot/limine/limine-uefi-cd.bin \
        -efi-boot-part --efi-boot-image --protective-msdos-label \
        iso_root -o image.iso

./limine/limine bios-install image.iso
qemu-system-x86_64 -cdrom image.iso -m 256M
