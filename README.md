# StatForge

StatForge adalah proyek aplikasi statistik Android yang dirancang bekerja di
perangkat, dengan mesin Rust dan antarmuka Android. Mesin awal dan aplikasi
standalone sudah ada, begitu pula modul bridge native Rust–Android. Produk
**belum selesai**: sebagian besar metode masih berstatus planned dan pemanggilan
bridge di perangkat belum terbukti lulus. Jangan gunakan kandidat sebagai rilis
produksi.

Tiga peran mengerjakannya secara paralel: CORE membangun mesin, APP membangun
antarmuka, dan PLATFORM mengerjakan infrastruktur, pengujian independen, serta
rilis. Kesepakatan bersama ada di [Charter](docs/CHARTER.md); instruksi lengkap
PLATFORM tersimpan di [master prompt](docs/agents/platform/MASTER_PROMPT.md).
Lihat [status terkini](docs/STATUS.md), [progres PLATFORM](docs/progress/platform.md)
dan [hambatan](docs/blockers/platform.md) untuk bukti dan hal yang belum lulus.

## Membangun dan memeriksa

- **Mesin Rust:** pasang Rust stable dengan `rustfmt` dan `clippy`, kemudian
  jalankan perintah berikut dari root. Pertama kali mungkin memerlukan internet
  untuk dependensi Cargo.

  ```sh
  cd rust-core
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo test --workspace
  ```

- **Aplikasi Android dengan bridge native:** pasang JDK 21, Android SDK,
  build tools dan NDK yang sesuai dengan proyek. Dengan `rust-core/Cargo.lock`
  yang sudah tersedia, build otomatis mengaktifkan bridge dan membutuhkan Rust
  serta `cargo-ndk`:

  ```sh
  rustup target add aarch64-linux-android x86_64-linux-android
  cargo install cargo-ndk --version 4.1.2 --locked
  cd android-app
  bash ./gradlew --no-daemon testDebugUnitTest lintDebug assembleDebug
  ```

  Debug default mencakup arm64 dan x86_64 untuk emulator; tambahkan
  `-Pstatforge.arm64Only=true` untuk kandidat arm64. Lockfile CORE dan generator
  UniFFI dipakai dengan `--locked`. Jika modul bridge atau lock CORE tidak ada,
  build dapat berjalan tanpa bridge; hasil tersebut bukan build mesin native.
  Bahkan bila build native berhasil, **JNI/perangkat dan kesiapan distribusi
  belum terbukti**.
- **Guard dan alignment:** Python 3 dan Git diperlukan; pemeriksaan ELF juga
  memerlukan `readelf`.

  ```sh
  python3 -m unittest discover -s qa/guard -v
  scripts/verify_elf_alignment.sh path/ke/library.so
  # atau: scripts/verify_elf_alignment.sh path/ke/aplikasi.apk
  ```

Pemeriksa ELF memeriksa segmen `LOAD`, termasuk keselarasan 16 KiB dan
kesesuaian offset/alamat; pemeriksaan alignment entri ZIP menggunakan
`zipalign` secara terpisah. Snapshot status lokal dapat dibuat dengan
`scripts/status.sh`; gunakan `--github-issues` untuk mengambil issue terbuka
(membutuhkan `gh` terautentikasi), `--catalog`/`--oracle-report` untuk masukan
mesin aktual, atau `--oracle-evidence` untuk run/annotasi hosted yang sudah
diverifikasi. Ringkasan workflow tidak disamakan dengan laporan coverage per
metode. Katalog dan laporan oracle tidak diambil dari fixture contoh.
Petunjuk CI, batas pengujian, dan cache dijelaskan
di [docs/ci](docs/ci/README.md); persyaratan signing serta lisensi distribusi
ada di [docs/release](docs/release/README.md).
