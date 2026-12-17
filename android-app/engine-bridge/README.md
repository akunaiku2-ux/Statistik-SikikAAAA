# Jembatan native

Modul ini tidak mengekspos gateway native dan tidak memasukkan JNA bila workspace
Rust atau lockfile CORE belum ada. Dengan keduanya tersedia, build membutuhkan
Rust, target Android (`aarch64-linux-android`, dan `x86_64-linux-android` untuk
emulator), NDK, serta `cargo-ndk` 4.1.2. `statforge.arm64Only=true` membatasi
build pada arm64. Generator Kotlin memakai UniFFI 0.33.0; kode hasil generator
tidak di-commit. Jangan menganggap build/tes host sebagai bukti JNI/perangkat.
Sampai lockfile diverifikasi, modul hanya fallback kosong dan tidak dipakai untuk
rilis produksi. Jalankan audit dependensi dan cek ELF/APK sebelum distribusi.
