# CI saat ini

`ci-guard.yml` berjalan pada PR menuju `main` dan push ke `main`, membatalkan run lama dalam grup yang sama, dan menguji aturan kepemilikan. Pada PR ia juga memeriksa selisih seluruh jalur terhadap prefix branch agen. Cabang tanpa prefix agen tidak dibatasi Charter. Tidak ada cache karena belum ada Cargo, Gradle, atau R yang digunakan dalam workflow. Workflow ini belum memeriksa secret, ukuran file, actionlint, maupun YAML secara otomatis; itu pekerjaan lanjutan.

Jika guard gagal, cek jalur yang dilaporkan dan pindahkan pekerjaan ke pemilik yang benar melalui issue. Jangan mengubah aturan untuk menutupi pelanggaran. Kebijakan perlu dijalankan dari sumber tepercaya dengan proteksi GitHub agar tidak bisa diubah oleh PR yang sedang diperiksa.

`ci-contract.yml` menjalankan tes definisi dan contoh skema pada perubahan kontrak atau tes terkait. Ia memasang `jsonschema==4.23.0` tanpa cache; belum menjalankan mesin maupun oracle. Penambahan file Rust/Android parsial di main belum membenarkan cache build: belum ada Cargo manifest ataupun proyek Gradle lengkap yang dipakai workflow.
