# CI saat ini

- `ci-guard.yml` berjalan pada PR menuju `main` dan push ke `main`, membatalkan run lama, membatasi waktu, menguji aturan kepemilikan dan alignment ELF, memeriksa ukuran berkas serta pola umum kredensial, dan menjalankan actionlint. Pemindai sederhana bukan pengganti secret scanning penuh. Pada PR, guard juga memeriksa selisih jalur terhadap prefix branch agen; cabang lain bebas sesuai Charter.
- `ci-contract.yml` menjalankan tes definisi dan contoh skema pada perubahan kontrak atau tes terkait. Ia memasang `jsonschema==4.23.0` tanpa cache; belum menjalankan mesin.
- `ci-oracle.yml` menghasilkan fixture R dan menguji pembanding serta validasi fixture. Fixture tersimpan sebagai artefak selama tujuh hari. Belum ada perbandingan dengan mesin.

Tidak ada cache build Cargo/Gradle karena belum ada manifest/proyek lengkap yang dipakai workflow. Go hanya digunakan sebagai alat instalasi actionlint dan cache setup-go dimatikan. Bila guard gagal, cek jalur yang dilaporkan dan gunakan issue untuk pemilik yang benar. Job ownership memuat peta dan skrip dari commit base, bukan dari checkout head PR. Namun definisi workflow itu sendiri masih dapat diubah oleh PR; gunakan ruleset/workflow wajib yang dikelola dari sumber tepercaya sebelum mengandalkannya sebagai pengendali keamanan.

`ci-rust.yml` memeriksa keberadaan `rust-core/Cargo.toml`. Jika tidak ada, pekerjaan Rust dilewati secara eksplisit dalam ringkasan job; tes kebijakan SPDX tetap berjalan. Jika ada, action toolchain dan `Swatinem/rust-cache@v2` (workspace `rust-core`) aktif lalu menjalankan fmt, clippy, test dan pemeriksaan ekspresi lisensi metadata Cargo yang konservatif. Status hijau saat workspace tidak ada **bukan** bukti build Rust. `cargo deny`, advisori, teks lisensi, Gradle dan audit APK masih belum diterapkan; lihat `qa/licenses/README.md`.

Jika `rust-core/stat-linalg/Cargo.toml` hadir, workflow Rust juga menjalankan crate tes terpisah `qa/nist-check` terhadap data bersertifikat Longley, Norris, dan NoInt1. Kegagalan format tidak menyembunyikan hasil tes/clippy/audit/NIST lainnya, tetapi tetap menggagalkan job.

`ci-nist.yml` secara terjadwal, manual, dan pada perubahan terkait mengunduh Longley dari sumber primer NIST dan membandingkan angka observasi, koefisien serta standard error dengan salinan yang disematkan; koneksi NIST adalah dependensi eksternal job ini. Perbandingan mengabaikan perbedaan format teks, bukan angka. Tes parser lokal tidak membuktikan sumber primer dapat diakses.
