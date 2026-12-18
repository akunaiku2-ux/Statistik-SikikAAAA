# Pengujian kontrak

`python3 -m unittest discover -s qa/contract-tests -v` memvalidasi skema dan
contoh sintetis (memerlukan `jsonschema`); contoh saja bukan bukti mesin nyata.
Untuk katalog mesin yang sudah dikumpulkan secara nyata:

```sh
python3 qa/contract-tests/check_catalog.py path/ke/catalog.json
```

Pemeriksa memvalidasi skema, mengembangkan ID yang disingkat dalam registri A.8,
memastikan seluruh ID muncul tanpa duplikasi dan menolak teks `panicked at`.
ID tambahan tetap diperbolehkan.

CI juga mengompilasi `qa/engine-probe` terhadap `stat-ffi` nyata. Mode
`contract-smoke` memeriksa dataset/rows, validasi, error, job summary dan
determinisme request/seed; mode `planned-smoke` memeriksa **setiap** metode
planned yang terdaftar, termasuk validasi, schema poll dan kode
`E_METHOD_NOT_IMPLEMENTED`. Run `49820912037` lulus untuk 119 metode planned.
Uji retensi hasil pada poll berikutnya lulus pada run CORE `49821291082`. `qa/perf` memeriksa pembatalan job workload tertentu <=1 detik,
bukan pembuktian semua jalur pembatalan.

Job `script-contract` terpisah memeriksa bahwa `run_script` mengembalikan
objek Result, bukan array. Setelah perbaikan CORE #19, run `49821607046` lulus
untuk satu skrip `summarize x` dan issue #16 ditutup; ini bukan bukti seluruh
semantik skrip atau setiap kombinasi perintah. Semua probe ini memakai API Rust
langsung, bukan JNI atau aplikasi Android; lihat `qa/engine-probe/README.md`.

Probe `script-semantics` tambahan menjalankan batch Stata dua perintah pada
engine langsung: memeriksa schema, urutan dan provenance kedua output,
penolakan parse sinkron, serta tidak adanya hasil parsial pada kegagalan
runtime. Jendela semua baris dan revision dibandingkan sebelum/sesudah sukses
dan gagal. Tes ini bukan bukti seluruh tata bahasa, pembatalan skrip, JNI,
atau efek pada metadata lain. Lihat job `script-contract` pada SHA terkait
untuk hasil aktualnya.

Probe `dataset-split-smoke` memisahkan dua kemungkinan: jika operasi masih
planned, harus ada `E_METHOD_NOT_IMPLEMENTED` dan dataset tidak berubah; jika
sudah tersedia, periksa penolakan kolom duplikat tanpa mutasi, revisi dan
undo/redo, integritas baris mentah, serta tiga rata-rata summary per grup
(termasuk grup missing) dengan batas absolut 1e-10 dan determinisme pengulangan.
Validasi ini memeriksa facade host, bukan JNI; periksa hasil run spesifik untuk
mengetahui cabang mana dieksekusi, planned bukan pass grouped numerik.

Probe `dataset-weight-smoke` memisahkan status planned/nonmutasi dari hasil
numerik. Jika tersedia, ia menguji frekuensi positif, nol dan missing, menolak
edit frekuensi pecahan tanpa mutasi, dan memeriksa undo/redo serta baris mentah.
Summary dan OLS dibandingkan dengan nilai yang dihitung dari replikasi kasus
`(x,y)=(0,1),(1,4),(1,4),(2,10)` pada toleransi absolut 1e-10; dua kasus raw
missing dan satu frekuensi nol diuji. Ini bukan cakupan semua bobot, filter,
split, atau JNI; planned bukan pass numerik.
Probe ini juga menerapkan filter `x > 0` dengan bobot aktif dan membandingkan
summary terhadap replikasi `[4,4,10]`, sambil memeriksa revision, mask aktif,
dan row window tetap mentah; ini hanya satu interaksi, bukan cakupan penuh.

Untuk batch skrip terbatas tersebut, checker juga menguji empat nilai referensi
independen: `n=4`, mean x `2.5`, OLS intercept `1.0` dan slope `1.9`, dengan
batas absolut 1e-10. Ini menguji isi dua tabel aktual, bukan semua sel/statistik
atau keseluruhan bahasa skrip; tidak menggantikan oracle R maupun tes JNI.

Probe `dataset-split-weight-smoke` menguji interaksi grup dan bobot frekuensi
bersamaan melalui tiga grup (A, B, missing); referensi eksplisitnya A=[1,3,3],
B=[10,20], missing=[4,4,8] dan cek count, mean, sample standard deviation, minimum, median, serta maksimum dengan toleransi absolut 1e-10. Split atau bobot
yang planned wajib menolak secara atomik dan tidak dianggap numerical pass.
Fixture ini tidak membuktikan semua jenis bobot, semua interaksi atau JNI.

Probe `dataset-compute-smoke` memeriksa satu dataset host empat baris: zscore
sampel `[-1,0,1,null]`, kuadrat `[4,0,4,null]`, `2^3^2=512`,
`lag(x,2)=[null,null,-2,0]`, offset maksimum `1000000` (seluruhnya missing) dan operasi undo/redo; sintaks salah, offset nol serta `1000001` harus menolak tanpa mutasi. Perbandingan numerik
absolut 1e-10. Ini memeriksa subset ekspresi yang kini tersedia di main, bukan
seluruh compute, filter/split/bobot, pengujian JNI, atau jaminan statistik umum.

Probe `dataset-export-smoke` menggunakan direktori sementara milik runner;
membandingkan byte CSV/TSV CRLF (koma, newline, missing, string kosong),
metadata, penggantian file lama, dan kegagalan pada direktori tujuan berisi
marker dengan pemeriksaan sisa file sementara. Tidak membuktikan crash
atomicity, konkurensi pembaca, semua codec atau ekspor melalui JNI.

Probe kandidat `project-archive-smoke` menguji subset arsip `.sforge` v1
session-bound: produser ZIP Python membangun satu `project.json` regular Unix,
dan dua arsip dengan metadata symlink/nama traversal yang harus ditolak. Isi
proyek yang dibuka dibandingkan dengan keluaran pembukaan arsip asli, sedangkan
identitas dan binding diperiksa tersendiri. Ini bukan bukti interoperabilitas
umum, Parquet, persistensi lintas sesi, pemeriksaan semua arsip berbahaya, atau
JNI. Jalur ini digunakan pada CI kontrak dan dispatch lintas agen; hasil CI nyata harus
diperiksa sebelum menyatakan lulus.

Probe host `filter-group-smoke` memeriksa sebuah kelompok AND dan OR terhadap
n/missing/mean yang dihitung manual, penggantian mask, penolakan grup satu
kondisi tanpa perubahan seleksi/baris, serta undo/redo. Ini satu fixture, bukan
pengujian semua jenis perbandingan/missing, parser skrip, atau JNI.

Probe host `dataset-multi-sort-smoke` menguji dua permutasi multi-key
(group asc/skor desc dan group desc/skor asc) yang dihitung manual, stabilitas tie, dua jenis
missing, keselarasan kolom/bobot/mask filter, input duplikat atomik dan
undo/redo. Ini fixture terbatas, bukan seluruh tipe/arah atau JNI.

Fixture compound-filter kedua menguji system-missing dan user-missing: kondisi
`is_missing(x) OR group=B` dan `x != -99 AND group != B` dibandingkan dengan
n/mean yang dihitung manual, termasuk penolakan tipe tidak cocok, undo/redo,
dan pelestarian raw rows. Ini belum mencakup semua perbandingan atau JNI.
