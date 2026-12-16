# Progres PLATFORM

Tanggal audit: 2026-12-16. Fase P0/P1 awal, belum selesai.

## Audit dan hasil nyata
- `git fetch --all`: berhasil; `origin/main` pada audit berisi satu file, `LICENSE`. Tidak ada workflow sebelumnya untuk dioptimasi. `gh pr list --state open` dan issue `for:platform`: tidak ada hasil pada saat audit.
- `command -v R`, `cargo`, dan `actionlint`: tidak ditemukan pada PATH. Python 3, Git, GCC, dan readelf tersedia. Belum diperiksa semua kemungkinan toolchain atau alternatif instalasi.
- Master prompt disimpan utuh pada `docs/progress/platform-master-prompt.md`; Bagian A disalin ke `docs/CHARTER.md`.
- `python3 -m unittest discover -s qa/guard -v`: 3 tes lulus.
- `python3 scripts/check_ownership.py --branch agent-platform/test --base HEAD --head HEAD`: berhasil, 0 jalur.
- PyYAML diinstal sementara di `/tmp`; `yaml.safe_load` berhasil membaca `ci-guard.yml`. actionlint belum dijalankan.
- Dengan GCC, shared object ELF beralignment 0x4000 diterima (4 LOAD); objek 0x1000 ditolak sebagaimana diharapkan. Pemeriksaan ini tidak memeriksa ZIP alignment APK.

## Berikutnya

Tambah pengujian guard integrasi dan penegakan dari sumber tepercaya; lengkapi actionlint, pemindai secret dan ukuran; siapkan kontrak, oracle R, harness, bridge dan CI bersyarat; jalankan tes nyata saat CORE/APP tersedia. Buat pipeline rilis dan audit lisensi; jangan mengklaim APK atau hasil oracle sebelum benar-benar diuji. Peta jejak ada di `platform-traceability.md`.

## 2026-12-16 — siklus lanjutan

- `git fetch --all` melihat `origin/main` di `8c693d1`, termasuk PR PLATFORM #2 yang telah di-merge serta pekerjaan awal CORE dan APP; branch sesi dimajukan secara fast-forward. `rust-core/.cargo/config.toml` dan kontrak Kotlin APP sekarang ada, tetapi belum ada Cargo manifest atau proyek Gradle lengkap, sehingga belum ada build yang dapat dijalankan. Check `guard` pada PR #2 berstatus SUCCESS di GitHub Actions.
- Delapan skema JSON Schema 2020-12 untuk bentuk A.7 ditambahkan di `contracts/v1`; validasi skema serta contoh positif/negatif: `PYTHONPATH=/tmp/statforge-contract-deps python3 -m unittest discover -s qa/contract-tests -v` — 4 tes lulus menggunakan jsonschema 4.23.0. Ini **bukan** validasi keluaran mesin nyata. Workflow `ci-contract.yml` menjalankan tes skema, belum kontrak mesin.
- `python3 -m unittest discover -s qa/guard -v` — 4 tes lulus, termasuk integrasi git rename dan kebijakan cabang manusia. `yaml.safe_load` membaca kedua workflow tanpa error; actionlint belum tersedia.
- Permintaan lisensi dari CORE dijawab di `docs/requests/from-platform/20261216-to-core-license-policy.md`; tidak mengasumsikan izin relisensi. GPL root dan lisensi dependensi pihak ketiga harus ditinjau terpisah sebelum distribusi.
- Berikutnya: validasi skema terhadap implementasi sebenarnya dan konvensi tipe yang masih ambigu, bangun oracle dan harness, toolchain/build, release, tes lisensi dan guard dari sumber tepercaya. Pekerjaan masih jauh dari DoD.

## 2026-12-16 — oracle, guard, dan verifikasi lanjutan

- Menambahkan generator oracle R berbasis `stats` untuk 36 kasus deterministik OLS, t satu sampel, dan ANOVA satu arah beserta validator dan workflow `ci-oracle.yml`. Belum ada pemanggilan mesin atau referensi profil selain neutral; slot/opsi dan pemetaan hasil masih usulan yang harus diperiksa terhadap katalog.
- R native tidak tersedia. Sebagai alternatif, memasang `webr@0.6.1` sementara di `/tmp` melalui npm dan menjalankan generator dalam R WebAssembly 4.6.0: 36 fixture dihasilkan. `python3 qa/oracle/test_fixtures.py /tmp/statforge-fixtures` memvalidasi seluruh fixture dan rumus dasar independen OLS, t dan F; 36 request juga lulus skema. R pada GitHub Actions Linux masih perlu dibuktikan.
- `python3 -m unittest discover -s qa/oracle-harness -v`: 5 tes lulus untuk pembanding numerik awal; ini belum harness Rust dan tidak memanggil mesin. Status kosong dilaporkan `not_run` dan bukan sukses.
- `python3 -m unittest discover -s qa/guard -v`: 7 tes lulus; tambah pemindai sederhana ukuran berkas dan pola kredensial dengan nilai disamarkan. Ini bukan pemindai secret lengkap. `python3 -m unittest discover -s qa/elf -v`: 2 tes integrasi lulus dengan GCC/readelf; memeriksa ELF dan APK campuran.
- Ditambahkan job actionlint menggunakan Go; action dan prosedur `go install` diperiksa melalui GitHub API. `actionlint` lokal belum dijalankan: unduh aset rilis terhalang host release-assets. Menunggu hasil CI aktual; jangan menganggap lint telah lulus sampai ada bukti.
- Setelah push `74c81b4`, GitHub Actions run `49788822659` gagal karena kesalahan sintaks YAML pada baris pemanggilan actionlint. Diperbaiki dengan block scalar dan ketiga workflow dibaca ulang menggunakan PyYAML; hasil CI perbaikan masih perlu diperiksa.
- GitHub Actions PR #6 pada commit `3fbce0e`: run guard `49788945912` sukses untuk job guard dan actionlint; run oracle `49788945931` sukses untuk pembuatan fixture, tes pembanding, validasi dan upload artefak. Ini tidak membuktikan kesesuaian mesin.
- Toleransi fixture deterministik dipersempit menjadi absolut `1e-10`, relatif `0` sesuai batas Charter. Generator diulang pada webR dan 36 fixture lulus validator.
- `scripts/status.sh --github-issues` menghasilkan status dari progres lokal dan issue terbuka; katalog/laporan mesin yang tidak diberikan dilaporkan tidak tersedia. `python3 -m unittest discover -s qa/guard -v`: 9 tes lulus termasuk dua tes status. Issue dibatasi ke 100 terbaru dan diberi label demikian di hasil.

## 2026-12-16 — prasyarat bridge dan rilis

- PR #6 di-merge ke main setelah GitHub Actions pada commit `a7f9c6f`: guard, actionlint dan generator oracle sukses. Ini menyelesaikan unit kerja, bukan seluruh DoD.
- `python3 scripts/check_bridge_readiness.py` melaporkan `ready: false`: antarmuka engine-api ada, tetapi manifest workspace/FFI, lock UniFFI, wrapper dan konfigurasi Gradle lengkap belum ada pada main yang diperiksa. `python3 -m unittest discover -s qa/bridge -v`: 2 tes lulus, termasuk versi UniFFI ambigu dan TOML tidak valid.
- Tidak membuat direktori `android-app/engine-bridge` placeholder, karena itu dapat memicu include modul yang tidak bisa dibangun oleh APP. Rencana dan batas pemeriksaan ada di `qa/bridge/README.md` dan `docs/release/README.md`. Rilis dan APK tetap belum ada.
- Memisahkan job ownership agar mengambil skrip dan peta dari commit base, bukan checkout head PR, dan mengambil ref PR untuk diff. Ini mengurangi risiko PR mengubah aturan evaluasi sendiri, tetapi belum merupakan batas keamanan penuh karena definisi workflow PR masih dapat diubah; ruleset/workflow wajib yang tepercaya tetap diperlukan. Perubahan job harus diuji pada Actions.
- GitHub Actions `49789628593` pada commit `a599775`: guard, actionlint dan job ownership menggunakan base policy lulus. Job ownership pada PR sesi ini memeriksa branch tanpa prefix agen, sehingga hasil ini belum membuktikan penolakan PR yang melanggar prefix.
- Runner memberi peringatan deprecation Node 20 untuk checkout v4. Tag `actions/checkout@v6` dan `actions/setup-go@v6` serta runtime Node 24 diverifikasi melalui GitHub API; workflow diperbarui, menunggu hasil CI ulang.
- PR #7 di-merge setelah commit `06aaee8` lulus seluruh lima check GitHub Actions: guard, ownership, actionlint, schema dan generator oracle. Checkout/setup-go Node 24 berhasil dipakai. PR ini tidak menyelesaikan implementasi bridge maupun rilis.

## 2026-12-16 — perluasan oracle dan fondasi CI Rust

- `git fetch --all` melihat main masih belum memiliki Cargo manifest/Gradle lengkap; PR CORE #5 berisi manifest Rust tetapi belum digabung. Workflow Rust sekarang mendeteksi manifest, dan hanya mengaktifkan setup/cache/build bila benar-benar ada; bila tidak, ringkasan CI menyatakan tidak ada tes Rust. Nama action dan input diverifikasi melalui GitHub API. Belum ada klaim build Rust lulus.
- Generator oracle diperluas menjadi 72 kasus deterministik untuk enam metode: OLS, t satu sampel, Welch, t berpasangan, Pearson dan ANOVA satu arah. `node /tmp/statforge-webr/run.mjs` menjalankan R WebAssembly 4.6.0; validator Python memeriksa 72 kasus termasuk rumus t, derajat kebebasan dan korelasi; seluruh 72 request lulus skema. Belum dibandingkan dengan mesin.
- `qa/contract-tests/check_catalog.py` memeriksa skema, 121 ID A.8 (singkatan dikembangkan), duplikasi, dan panic text pada katalog yang disediakan. `PYTHONPATH=/tmp/statforge-contract-deps python3 -m unittest discover -s qa/contract-tests -v`: 7 tes sintetis lulus; mesin belum tersedia, sehingga katalog nyata belum diuji. Varian di dalam tanda kurung A.8 belum dianggap ID terpisah.
- `scripts/check_cargo_licenses.py` memeriksa metadata SPDX dengan allowlist A.9 dan pengecualian crate proyek yang dibatasi nama dan path. `PYTHONPATH=/tmp/statforge-lic python3 -m unittest discover -s qa/licenses -v`: 4 tes lulus, termasuk LGPL/GPL, ekspresi gabungan dan metadata kosong. Pemeriksaan metadata tidak menggantikan cargo-deny, audit teks, Gradle/APK, advisori atau kewajiban GPL; metadata nyata belum tersedia untuk diaudit.
- Main bergerak ke `190bb7d`, sehingga Rust workspace `stat-linalg` sekarang ada. Dalam PR #8, CI `49790734500` mengaktifkan toolchain dan cache dan gagal pada `cargo fmt --all -- --check` (exit 1); sandbox tidak dapat mengunduh log runner karena host logs dibatasi. Issue lintas-agen [#9](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/9) dibuat agar CORE memeriksa dan memperbaiki wilayahnya. CI tidak dilonggarkan; clippy, tes dan audit metadata dibuat berjalan independen setelah kegagalan fmt agar bukti lain tetap terkumpul, dengan kegagalan fmt tetap menggagalkan job.
- GitHub Actions `49790734266` berhasil menghasilkan dan memvalidasi 72 fixture pada R Linux; ini tetap bukan hasil mesin.
- CI Rust `49791046501` terhadap workspace nyata: `cargo fmt` gagal; `cargo clippy`, `cargo test --workspace`, dan pemeriksaan ekspresi lisensi metadata masing-masing sukses. Hasil ini tidak membuktikan APK, bridge atau kepatuhan lisensi distribusi; issue #9 masih terbuka.
- Menyiapkan crate QA independen yang memanggil `stat-linalg` dengan dataset Longley dan koefisien bersertifikat NIST. Sumber primer NIST tidak dapat diakses dari sandbox; salinan dari arsip statsmodels pada commit tetap, sumber dan SHA-256 dicatat, serta skrip unduh sumber primer disiapkan. Uji memakai batas relatif 1e-10 untuk NIST Longley berpresisi terbatas dan bukan pengganti toleransi absolut Charter Rust-vs-R. Compiler native tidak tersedia di sandbox; hasil tes Rust QA ini harus menunggu CI.
- CI `49791337993`: tes Rust independen `qa/nist-check` terhadap data dan koefisien Longley lulus; clippy, tes workspace dan audit metadata lulus. Job tetap gagal akibat `cargo fmt` pada kode CORE (issue #9). Ini bukti numerik untuk satu dataset `stat-linalg`, bukan hasil `run_method` atau keseluruhan oracle.
- Pembanding oracle sekarang menghasilkan ringkasan per metode dalam JSON/Markdown dan menolak status planned/implemented yang saling bertentangan; `python3 -m unittest discover -s qa/oracle-harness -v` menghasilkan 6 tes lulus.
- Memperluas crate QA NIST dengan Norris (intersep) dan NoInt1 (tanpa intersep), selain Longley, dari salinan sumber yang dipin dan didokumentasikan. Tes Rust baru ini belum dinyatakan lulus sebelum CI menjalankannya.
- CI `49791578907` lulus pengujian NIST Longley, Norris dan NoInt1 terhadap `stat-linalg`, clippy, tes workspace dan metadata lisensi; job tetap gagal pada format CORE yang dilacak di #9.
- Oracle diperluas ke 108 kasus/9 metode (menambah Spearman dan Kendall tau-b dengan ties, serta Shapiro–Wilk). Generator dijalankan di webR 4.6.0; validator independen dan seluruh skema request lulus. Snapshot 108 fixture disimpan di `tools/oracle_r/fixtures`; CI juga membandingkan nilai yang digenerasi ulang terhadap snapshot, bukan terhadap mesin.
- CI oracle `49791937164` menghasilkan 108 fixture di R Linux, memvalidasi snapshot webR dan menemukan nilai referensi cocok dalam batas absolut 1e-10. Tidak ada keluaran mesin pada perbandingan ini. Peringatan Node 20 dari upload-artifact v4 ditangani dengan menaikkan ke `actions/upload-artifact@v6`, tag dan runtime Node 24 diverifikasi melalui GitHub API; hasil CI ulang belum diketahui.
- Pemeriksa ELF diperketat untuk memeriksa kongruensi `p_offset` dan `p_vaddr` modulo 16 KB, selain alignment segmen. `python3 -m unittest discover -s qa/elf -v`: 3 tes lulus, termasuk ELF yang sengaja dibuat tidak kongruen. Ini tetap tidak menguji ZIP alignment APK.
- CI `49792143755` kembali memvalidasi oracle Linux dan upload artifact v6; CI `49792143769` kembali lulus clippy, tes workspace, tiga NIST dan audit metadata, tetapi gagal format CORE. Agar temuan lintas-agen dapat didiagnosis meski sandbox tidak dapat mengunduh log, CI sekarang menerbitkan hingga 30 baris output rustfmt sebagai anotasi error dan tetap mengembalikan exit code gagal.
