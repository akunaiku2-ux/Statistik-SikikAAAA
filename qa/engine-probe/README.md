# Sondasi katalog mesin nyata

Sondasi Rust ini memanggil langsung `statforge::list_methods()` dari crate
`rust-core/stat-ffi`, lalu mengeluarkan JSON mentah ke stdout. Ia tidak membuat
hasil palsu atau mengubah kode CORE. Jalankan ketika crate dan API tersebut ada:

```sh
cargo run --quiet --manifest-path qa/engine-probe/Cargo.toml > /tmp/catalog.json
python3 qa/contract-tests/check_catalog.py /tmp/catalog.json
```

Checker membutuhkan `jsonschema` dan memvalidasi schema serta semua ID A.8.
Ini bukan tes UniFFI/JNI; mode tambahan di bawah menguji job asinkron, dataset dan perbandingan angka secara langsung melalui API Rust. Jika crate/API belum tersedia, tes tidak
boleh dilaporkan lulus; jika API berubah, perbaiki adaptor sesuai kontrak nyata.

`check_ols.py` menjalankan setiap dari 12 fixture OLS R lewat dataset in-memory
`stat-data` dan `Session::run_method`/`Job::poll` nyata. Adaptor secara eksplisit
mengubah nama slot fixture `y`/`x` ke nama katalog CORE `dependent`/`predictors`
dan opsi `intercept` ke `include_intercept`; data dan ekspektasi tidak diubah.
Koefisien, derajat bebas, dan R² dipetakan dari tabel hasil berdasarkan ID dan
label baris, lalu dibandingkan dengan toleransi fixture. Standard error tidak
disimpulkan sendiri: bila tidak ada di keluaran, kasus dilaporkan **partial**
dan pemeriksaan keluar nonzero. Ini bukan pengujian Android/UniFFI dan belum
mengganti harness menyeluruh untuk semua metode. Job ini dipicu dispatch CORE,
terpisah dari validasi katalog dan pemeriksaan fmt/clippy/test.

Mode `contract-smoke` menjalankan sesi nyata in-memory dan mengeluarkan DatasetInfo,
rows window dengan satu nilai hilang, hasil validasi, hasil job summary, error
job planned, dan error dataset hilang. `qa/contract-tests/check_engine_smoke.py`
memvalidasi sembilan respons terhadap schema dan memeriksa perilaku penting
secara independen, termasuk hasil yang tetap tersedia pada poll berikutnya. Metode planned dipilih dari katalog nyata; jika tidak ada metode planned,
tes gagal secara eksplisit dan perlu disesuaikan, bukan membuat klaim palsu. Ini pengujian API Rust langsung,
bukan JNI/Android.

Mode `script-smoke` menjalankan skrip Stata `summarize x` pada dataset nyata dan
mengeluarkan poll mentah. `check_script_poll.py` memvalidasinya terhadap schema
job/result v1; job terpisah menolak array pada `result`. CORE memperbaiki
bentuknya pada PR #19 dan run `49821607046` lulus; issue #16 ditutup. Satu
contoh skrip tidak membuktikan seluruh semantik bahasa skrip.

Mode `planned-smoke` membaca seluruh status `planned` dari katalog nyata,
memanggil validasi dan menjalankan setiap ID terhadap dataset in-memory, lalu
`check_planned.py` memvalidasi schema, cakupan ID, dan kode
`E_METHOD_NOT_IMPLEMENTED` pada setiap poll. Jika tidak ada metode planned,
angka nol dilaporkan sebagai nol, bukan bukti ada metode yang diperiksa.
Ini tetap API Rust langsung, bukan JNI; perubahan belum terbukti sampai CI
menjalankan probe terhadap SHA tertentu.

`check_summary.py` membandingkan 12 fixture R deskriptif termasuk missing dan
quartile type 7 terhadap tabel job engine. Fixture juga memuat skewness,
excess kurtosis, galat baku momen, dan interval t 95%; pemeriksaan perluasannya
wajib bila katalog engine memuat referensi `joanes-gill-1998`. Sebelum marker itu
ada, hanya statistik dasar yang dibandingkan dan ringkasan menyatakan momen
lanjutan belum diiklankan—bukan lulus palsu untuk fitur tersebut. Checker
langsung membaca katalog bila `--catalog` tidak diberikan, dan pemeriksaan
boundary juga menguji null/degenerate CI serta momen pada ukuran sampel kecil.
CI pada SHA terkait harus diperiksa untuk bukti hasil nyata.

Quick PR tetap menjalankan satu kasus eksplisit untuk OLS, summary, explore,
frequencies, dan crosstab association sebagai pemeriksaan terarah, lalu
menjalankan `qa/oracle-harness` atas seluruh fixture JSON yang dikomit.
`verify_rust_report.py` mencocokkan hasil aktual engine dengan daftar fixture
dan katalog; setiap metode `implemented` harus memiliki seluruh perbandingan
fixture yang lulus. Referensi tersimpan dipakai apa adanya—fresh R generation,
NIST facade suites, dan sejumlah boundary probes terpisah adalah **NOT RUN**.
`check_explore.py --catalog` hanya memperbolehkan skip ketika status catalog
nyata adalah `planned`; catalog invalid atau status implemented tanpa laporan
tetap gagal.

`check_coverage.py` membandingkan katalog nyata dengan daftar adaptor yang
tersedia dan laporan lengkap tiap fixture; metode `implemented` baru tanpa
adaptor, fixture, atau laporan kasus lulus menggagalkan CI. Ini hanya guard
cakupan untuk kasus yang ada, bukan bukti bahwa semua profil, tepi numerik,
atau JNI telah teruji. Laporan JSON/Markdown merangkum status per ID saat
langkah coverage tercapai; status planned hanya mencerminkan katalog, bukan
kelulusan numerik. Langkah coverage tetap mencoba menghasilkan laporan bila pembanding gagal;
namun jika probe/katalog tidak dapat dibuat, laporan bisa tidak tersedia dan
kegagalan job tetap terlihat.

`check_summary_edges.py` menjalankan empat kasus batas tambahan pada job engine
nyata: satu observasi (SD/SE null), semua nilai konstan, semua missing, dan
perhitungan overflow. Pemeriksaan ini adalah pengujian perilaku/error, bukan
fixture R atau bukti JNI; laporan terpisah diunggah bila probe dapat dijalankan.

`check_explore_edges.py` menyiapkan enam kasus batas untuk explore (satu
observasi, konstan, semua missing, sampel kecil, dan opsi bin nol/terlalu banyak).
Semua pemeriksaan explore berjalan hanya ketika catalog nyata berstatus
`implemented`; status `planned` menghasilkan **NOT RUN**, bukan pass. Pemeriksaan
histogram/bin adalah kontrak adapter yang harus direview bersama CORE, bukan
referensi numerik R atau bukti JNI.

`check_ols_edges.py` memeriksa empat perilaku job OLS langsung: listwise deletion
beserta warning, matriks singular, observasi terlalu sedikit dan semua missing.
Ini pengujian contoh batas/error, bukan cakupan menyeluruh atau JNI.

CI `50036258255` lulus Longley NIST melalui facade host OLS multivariat:
tujuh estimasi dan tujuh standard error, dengan toleransi relatif 1e-10 dan
lantai absolut 1e-10. Ini bukan batas absolut Rust-vs-R Charter atau JNI.
