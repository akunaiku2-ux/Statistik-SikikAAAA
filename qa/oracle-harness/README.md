# Pembanding awal oracle

`python3 compare.py FIXTURE_DIR responses.json --output report.json` membandingkan nilai numerik **yang sudah diekstrak** dari hasil mesin terhadap fixture, dengan batas `abs + rel * abs(expected)`. Masukan berupa objek yang memetakan jalur relatif fixture ke `{"status":"implemented","values":{"nama":angka}}` atau `{"status":"planned"}`. Nilai hilang/non-finite gagal; kasus tanpa input menjadi `not_run` dan membuat exit nonzero; `planned` dilaporkan sebagai `not_implemented`, tidak dianggap data numerik sukses.

Ini **belum** harness Rust dan belum memanggil `run_method`/`poll`, memeriksa klaim planned ke katalog, atau memastikan pemetaan angka yang disediakan benar. Jangan gunakan input yang direkayasa dari expected sebagai bukti bahwa mesin lulus. Adaptor nyata dibutuhkan saat API metode dan tabel hasil tersedia.

Opsi `--markdown report.md` menulis ringkasan per metode selain JSON. Status campuran `implemented` dan `planned` untuk fixture metode yang sama dianggap inkonsisten dan gagal; `not_run` tidak pernah menjadi lulus. Laporan tetap bergantung pada input ekstraksi dan belum memverifikasi asalnya dari mesin.
