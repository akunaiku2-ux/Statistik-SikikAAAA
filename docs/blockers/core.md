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
5. **Alternatif compiler terdistribusi:** metadata/README paket NPM `@ai-ecoverse/wasi-rustc` menyatakan compiler berjalan sebagai WASI di SLICC dan menargetkan `wasm32-wasip1`, bukan host Linux atau Android. Paket itu tidak dipasang karena tidak menyediakan target yang diperlukan. Upaya memasang parser Rust `tree-sitter-language-pack` dari PyPI juga gagal saat build backend mencoba mengambil `rustup-init` dari `static.rust-lang.org` yang tidak terjangkau.

### Fallback yang dijalankan

- Menambahkan crate tanpa dependency `rust-core/stat-linalg` berisi Matrix, Householder QR, least-squares, dan tes unit tertulis. Ini source yang nyata, tetapi belum pernah dikompilasi atau dijalankan.
- Memasang `tree-sitter==0.25.2` dan `tree-sitter-rust==0.24.2` sebagai binary wheels sementara di `/tmp`; hasil parser: 0 error syntax. TOML diperiksa dengan Python `tomllib`; mirror aritmetika Python terpisah (bukan Rust) memberi galat rekonstruksi relatif `7.22e-16`, ortogonalitas `6.66e-16`, dan kasus kolom campuran koefisien `[9.999999999999996e-10, 1000000000.0]`. Semua ini **bukan** pengganti `cargo test` atau pemeriksaan tipe Rust.
- Menjalankan tes guard PLATFORM: 3 tes lulus. Ini menguji guard repo, bukan crate CORE.
- Melanjutkan hanya pada jalur CORE; UniFFI/JSON dan crate lain tidak dibuat sebagai stub.
- Pekerjaan C1 yang tersisa membutuhkan Rust/Cargo untuk host dan `aarch64-linux-android`, akses registry yang diizinkan untuk verifikasi dependensi, dan NDK/linker untuk pemeriksaan `.so` 16 KB. Ini kebutuhan lingkungan; tidak ada kredensial yang diminta atau disimpan.

## 2. Lisensi tingkat repositori belum selaras dengan Charter

File root `LICENSE` menyatakan GNU GPL v3. Charter A.9 melarang pustaka GPL ditautkan ke APK dan mensyaratkan dependensi APK permisif. Belum jelas apakah lisensi root dimaksudkan mencakup semua crate CORE. CORE tidak mengedit `LICENSE` karena file tersebut dimiliki PLATFORM. Permintaan non-blocking dikirim di `docs/requests/from-core/20261216T113154Z-to-platform-license-policy.md`.

## 3. Batas branch Arena

Prompt CORE mengusulkan prefix branch `agent-core/`, tetapi instruksi lingkungan sesi mewajibkan tetap bekerja di branch aktif `arena/d83567af-statistik-sikikaaaa` dan melarang pindah branch. Semua perubahan pada sesi ini tetap berada di branch aktif tersebut; tidak ada branch lain yang dibuat.

## Catatan GitHub

Repositori dapat diakses melalui `origin` dan `gh`. Pemeriksaan issue terbuka berlabel `for:core` tidak mengembalikan issue; daftar label repositori saat audit juga tidak memuat `for:core`/`for:platform`. Untuk temuan lintas-agen, fallback file di wilayah CORE digunakan sesuai A.6.
