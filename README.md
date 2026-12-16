# StatForge

StatForge adalah proyek aplikasi statistik Android yang dirancang bekerja di
perangkat, dengan mesin Rust dan antarmuka Android. Mesin awal dan aplikasi
standalone sudah ada, tetapi produk **belum selesai**: sebagian besar metode
masih berstatus planned dan aplikasi belum terhubung ke mesin Rust melalui
bridge native. Jangan gunakan hasil kandidat sebagai rilis produksi.

Tiga peran mengerjakannya secara paralel: CORE membangun mesin, APP membangun
antarmuka, dan PLATFORM mengerjakan infrastruktur, pengujian independen, serta
rilis. Kesepakatan bersama ada di [Charter](docs/CHARTER.md); instruksi lengkap
PLATFORM tersimpan di [master prompt](docs/progress/platform-master-prompt.md).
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

- **Aplikasi Android standalone:** pasang JDK 21 serta Android SDK/build tools
  yang sesuai dengan `android-app/gradle.properties`, lalu jalankan:

  ```sh
  cd android-app
  bash ./gradlew --no-daemon testDebugUnitTest lintDebug assembleDebug
  ```

  APK debug ini adalah aplikasi standalone; keberhasilan build **bukan** bukti
  bahwa bridge Rust, seluruh metode statistik, atau distribusi produksi siap.
- **Guard dan alignment:** Python 3 dan Git diperlukan; pemeriksaan ELF juga
  memerlukan `readelf`.

  ```sh
  python3 -m unittest discover -s qa/guard -v
  scripts/verify_elf_alignment.sh path/ke/library.so
  # atau: scripts/verify_elf_alignment.sh path/ke/aplikasi.apk
  ```

Pemeriksa ELF memeriksa segmen `LOAD`, termasuk keselarasan 16 KiB dan
kesesuaian offset/alamat; pemeriksaan alignment entri ZIP menggunakan
`zipalign` secara terpisah. Petunjuk CI, batas pengujian, dan cache dijelaskan
di [docs/ci](docs/ci/README.md); persyaratan signing serta lisensi distribusi
ada di [docs/release](docs/release/README.md).
