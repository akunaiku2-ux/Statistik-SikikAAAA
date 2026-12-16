# PLATFORM-0001: CI mengikuti teknologi yang benar-benar hadir

Status: diterapkan sebagian, 2026-12-16.

Repo awal hanya memiliki LICENSE. Tidak ada workflow, Cargo, Gradle, atau kode R. Maka belum memasang cache atau job build yang berpura-pura memverifikasi komponen yang tidak ada. Guard Python standar dijalankan pada PR ke main dan push main dengan timeout dan concurrency; tes lokal memeriksa kebijakan. Saat teknologi benar-benar hadir, tambahkan workflow dan cache yang cocok beserta pengujian nyata.

Peta kepemilikan menggunakan JSON (subset YAML) agar skrip tidak memerlukan dependensi eksternal. Diff berbasis merge-base dan `--no-renames` memeriksa nama lama dan baru. Cabang tanpa prefix agen bebas sesuai Charter; cabang Arena saat ini termasuk kategori itu. Pengujian ini bukan batas keamanan terhadap PR berbahaya yang dapat mengubah workflow atau skripnya sendiri: untuk penegakan tepercaya perlu ruleset/proteksi dan evaluasi kebijakan dari sumber tepercaya.
