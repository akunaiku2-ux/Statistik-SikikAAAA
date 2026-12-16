# Blocker CORE

**Diperbarui:** 2026-12-16 (UTC)
**Status:** aktif — pekerjaan kompilasi Rust belum dapat dimulai.

## 1. Toolchain Rust dan target Android tidak tersedia

`rustc`, `cargo`, `rustup`, `cargo-ndk`, Android NDK, dan R tidak tersedia. Cache source Cargo kosong. Akibatnya, source Rust, UniFFI, pengujian numerik, Clippy, dan pemeriksaan alignment ELF tidak dapat dibangun atau dijalankan di sandbox ini.

### Jalan keluar yang sudah dicoba

1. **Pencarian executable lokal:** `command -v` untuk `rustc`, `cargo`, `rustup`, dan `cargo-ndk`, pemeriksaan direktori lazim (`/usr/bin`, `/usr/local/bin`, `/opt`, direktori home), serta `find` di `/usr/local`, `/opt`, dan `/home/user`; tidak ditemukan executable.
2. **Pencarian instalasi Rustup/cache:** pemeriksaan `/root/.rustup`, `/home/user/.rustup`, `/usr/local/rust`, `/opt/rust`, target terpasang, dan `${CARGO_HOME:-$HOME/.cargo}/registry/src`; semuanya tidak ada atau kosong.
3. **Paket Debian tanpa jaringan:** `dpkg-query -W rustc cargo` tidak menemukan paket, cache `.deb` kosong, metadata APT tidak tersedia, dan `apt-get install --dry-run --no-download rustc cargo` menghasilkan `E: Unable to locate package rustc` serta `E: Unable to locate package cargo`.
4. **Audit lingkungan terkait:** `ANDROID_NDK_HOME`/`ANDROID_NDK_ROOT` tidak diset; `R --version` tidak dapat dijalankan. Registry crates.io juga tidak termasuk host yang diizinkan sandbox, sehingga versi crate dan lisensi transitif tidak bisa diperiksa dari sesi ini.

### Fallback yang dijalankan

- Menyelesaikan pekerjaan yang bisa dibuktikan tanpa toolchain: menyimpan master prompt, membuat ADR dan konfigurasi linker awal, mencatat progres/traceability, serta mengirim permintaan lisensi lewat protokol file non-blocking.
- **Tidak** menambahkan implementasi Rust yang tidak dapat dikompilasi atau menandai tes sebagai lulus.
- Pekerjaan C1 yang tersisa adalah membutuhkan Rust/Cargo untuk host dan `aarch64-linux-android`, akses registry yang diizinkan untuk verifikasi dependensi, dan NDK/linker untuk pemeriksaan `.so` 16 KB. Ini adalah kebutuhan lingkungan; tidak ada kredensial yang diminta atau disimpan.

## 2. Lisensi tingkat repositori belum selaras dengan Charter

File root `LICENSE` menyatakan GNU GPL v3. Charter A.9 melarang pustaka GPL ditautkan ke APK dan mensyaratkan dependensi APK permisif. Belum jelas apakah lisensi root dimaksudkan mencakup semua crate CORE. CORE tidak mengedit `LICENSE` karena file tersebut dimiliki PLATFORM. Permintaan non-blocking dikirim di `docs/requests/from-core/20261216T113154Z-to-platform-license-policy.md`.

## 3. Batas branch Arena

Prompt CORE mengusulkan prefix branch `agent-core/`, tetapi instruksi lingkungan sesi mewajibkan tetap bekerja di branch aktif `arena/d83567af-statistik-sikikaaaa` dan melarang pindah branch. Semua perubahan pada sesi ini tetap berada di branch aktif tersebut; tidak ada branch lain yang dibuat.

## Catatan GitHub

Repositori dapat diakses melalui `origin` dan `gh`. Pemeriksaan issue terbuka berlabel `for:core` tidak mengembalikan issue; daftar label repositori saat audit juga tidak memuat `for:core`/`for:platform`. Untuk temuan lintas-agen, fallback file di wilayah CORE digunakan sesuai A.6.
