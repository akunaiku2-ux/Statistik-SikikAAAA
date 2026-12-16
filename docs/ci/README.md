# CI saat ini

- `ci-guard.yml` berjalan pada PR menuju `main` dan push ke `main`, membatalkan run lama, membatasi waktu, menguji aturan kepemilikan dan alignment ELF, memeriksa ukuran berkas serta pola umum kredensial, dan menjalankan actionlint. Pemindai sederhana bukan pengganti secret scanning penuh. Pada PR, guard juga memeriksa selisih jalur terhadap prefix branch agen; cabang lain bebas sesuai Charter.
- `ci-contract.yml` menjalankan tes definisi dan contoh skema pada perubahan kontrak atau tes terkait. Ia memasang `jsonschema==4.23.0` tanpa cache; belum menjalankan mesin.
- `ci-oracle.yml` menghasilkan fixture R dan menguji pembanding serta validasi fixture. Fixture tersimpan sebagai artefak selama tujuh hari. Belum ada perbandingan dengan mesin.

Tidak ada cache build Cargo/Gradle karena belum ada manifest/proyek lengkap yang dipakai workflow. Go hanya digunakan sebagai alat instalasi actionlint dan cache setup-go dimatikan. Bila guard gagal, cek jalur yang dilaporkan dan gunakan issue untuk pemilik yang benar. Job ownership memuat peta dan skrip dari commit base, bukan dari checkout head PR. Namun definisi workflow itu sendiri masih dapat diubah oleh PR; gunakan ruleset/workflow wajib yang dikelola dari sumber tepercaya sebelum mengandalkannya sebagai pengendali keamanan.
