# Jembatan native

`engine-bridge` adalah Android library adapter untuk menghubungkan `:engine-api`
ke UniFFI `stat-ffi`. Jika `rust-core/Cargo.toml` dan `rust-core/Cargo.lock`
keduanya tersedia, modul mengaktifkan `NativeEngineGateway`, membangun library
host untuk `uniffi-bindgen`, menghasilkan binding Kotlin saat build (hasilnya
tidak di-commit), serta membangun `libstatforge.so` untuk `arm64-v8a` dan
`x86_64` menggunakan `cargo-ndk` 4.1.2. Properti `statforge.arm64Only=true`
membatasi ABI ke arm64. Linker memakai batas alignment 16 KB; hasil tetap harus
melewati verifier ELF/APK sebelum dianggap valid.

UniFFI generator harus cocok tepat dengan versi CORE di `rust-core/Cargo.lock`;
`qa/bridge-bindgen` dan `scripts/check_bridge_version.py` memeriksa kecocokan.
Build native membutuhkan Rust, target Android, Android NDK, dan cargo-ndk. JNA
AAR hanya menjadi dependensi saat native build aktif.

Jika workspace atau lockfile CORE belum ada, implementasi native tidak dimasukkan
ke source set produksi; modul tetap dapat dikompilasi sebagai fallback kosong
bersama `:engine-api`. Ini **bukan** bukti bahwa gateway tersedia pada konfigurasi
tersebut. Kode bridge memetakan fungsi `EngineGateway`/`EngineSession` dan
menerjemahkan `BridgeException.Json` menjadi `EngineException`. Tes unit atau
build host tidak membuktikan JNI berjalan pada Android.

Bukti terbaru yang tercatat: native Android E2E main SHA
`bd39add9199f9c6b2d0274f4062d62686ff4f437`, run
[50231330754](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50231330754),
lulus build APK/test APK, verifikasi engine x86_64 di APK, dan satu smoke native
pada emulator. Itu tidak membuktikan ABI arm64 di perangkat fisik, semua entry
point, atau persetujuan rilis. Lihat `docs/progress/platform.md`, Issue #22,
dan Issue #87 sebelum memakai hasil ini untuk keputusan produksi.
