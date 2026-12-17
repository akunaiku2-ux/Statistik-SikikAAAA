# Pembanding awal oracle

`python3 compare.py FIXTURE_DIR responses.json --output report.json` membandingkan nilai numerik **yang sudah diekstrak** dari hasil mesin terhadap fixture, dengan batas `abs + rel * abs(expected)`. Masukan berupa objek yang memetakan jalur relatif fixture ke `{"status":"implemented","values":{"nama":angka}}` atau `{"status":"planned"}`. Nilai hilang/non-finite gagal; kasus tanpa input menjadi `not_run` dan membuat exit nonzero; `planned` dilaporkan sebagai `not_implemented`, tidak dianggap data numerik sukses.

Ini **belum** harness Rust dan belum memanggil `run_method`/`poll`, memeriksa klaim planned ke katalog, atau memastikan pemetaan angka yang disediakan benar. Jangan gunakan input yang direkayasa dari expected sebagai bukti bahwa mesin lulus. Adaptor nyata dibutuhkan saat API metode dan tabel hasil tersedia.

Opsi `--markdown report.md` menulis ringkasan per metode selain JSON. Status campuran `implemented` dan `planned` untuk fixture metode yang sama dianggap inkonsisten dan gagal; `not_run` tidak pernah menjadi lulus. Laporan tetap bergantung pada input ekstraksi dan belum memverifikasi asalnya dari mesin.

## Adaptor engine yang tersedia

Keterbatasan di atas berlaku untuk `compare.py` generik. CI juga mempunyai
adaptor host nyata terpisah di `qa/engine-probe/check_ols.py` dan
`check_summary.py`: keduanya membuat dataset/menjalankan job melalui facade Rust,
mengekstrak tabel spesifik, lalu membandingkan fixture R. CI `50000566320`
lulus 12/12 fixture untuk masing-masing metode, kasus tepi, serta koefisien dan
standard error NIST Norris/NoInt1 pada facade host. Guard cakupan membandingkan
katalog nyata terhadap adaptor dan laporan. Metode lain, profil non-neutral,
JNI/perangkat dan cakupan seluruh statistik NIST tetap belum terbukti.
