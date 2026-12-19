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

## Harness Rust aktual

`cargo run --locked --manifest-path qa/oracle-harness/Cargo.toml -- tools/oracle_r/fixtures REPORT.json REPORT.md`
menjalankan seluruh fixture melalui facade `stat-ffi` Rust (`run_method` + `poll`) dengan dataset numerik/teks. Extractor membandingkan kolom numerik tabel hasil terhadap field R yang disebut eksplisit pada fixture, dengan pemetaan per tabel untuk OLS, deskriptif, frekuensi, asosiasi crosstabs, ANOVA dua arah, ANCOVA, dan MANOVA. Setiap metode berstatus `implemented` wajib memiliki fixture serta comparator lengkap yang lulus; tidak ada status lolos hanya karena terdaftar.
Untuk fixture metode `planned`, harness mengirim request minimal tersendiri dan
mensyaratkan job gagal dengan `E_METHOD_NOT_IMPLEMENTED`: ini **bukan** validasi
opsi atau nilai fixture planned dan bukan numerical pass. Hasil menyimpan kasus,
selisih, toleransi dan ringkasan per metode; CI menguji ulang kecocokan laporan
dengan katalog dan daftar fixture. Run `50033976661` (sebelum lockfile harness
di-adopsi) menghasilkan 24 pass numerik, 96 not-implemented, 10 metode; run
`50034379597` memverifikasi hasil sama dengan `--locked` dan 45 dependensi
registry harness sesuai lock CORE. Perluasan coverage 229 fixture kini memberi
referensi untuk setiap metode katalog `implemented`; fixture PCA dan
Kruskal–Wallis tetap `planned`, bukan numeric pass. Laporan coverage diturunkan
hanya setelah verifikasi exact set fixture, hasil mesin, dan status katalog.
Fixture ANCOVA/MANOVA kini memiliki extractor; validasi numerik hosted tetap wajib. Ini host facade, bukan JNI/perangkat atau semua profil.

Pada push main saja, jika harness menghasilkan selisih numerik yang terverifikasi,
job berizin issue menyiapkan contoh fixture, request, nilai R/Rust dan toleransi,
lalu membuat satu issue per metode/commit. Error infrastruktur tidak disajikan
sebagai regresi numerik. Tes negatif CI memutasi fixture **sementara** dan
memastikan badan issue terbentuk tanpa membuat issue; pembuatan issue GitHub
nyata hanya dijalankan bila ada kegagalan numerik pada main.

Setelah perluasan fixture, CI main `50037459290` memverifikasi 204 fixture
pada 17 metode: 24 pass numerik (summary/OLS) dan 180 respons planned
`E_METHOD_NOT_IMPLEMENTED`. Angka 180 itu bukan perbandingan numerik dan
belum memvalidasi opsi fixture.
