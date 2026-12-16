# CORE — Traceability awal dan audit completion

**Diperbarui:** 2026-12-16 (UTC)
**Status:** audit awal; **Definition of Done belum terpenuhi**. Matriks ini membedakan bukti dokumentasi dari implementasi yang belum ada.

| Persyaratan prompt | Modul/file pewujud yang direncanakan atau tersedia | Bukti/status saat audit |
|---|---|---|
| Permintaan pengguna: simpan master prompt persis | `docs/progress/core-master-prompt.md` | Tersedia; SHA-256 identik dengan lampiran: `48e9ce5685f4dc250273d828ecdfd9af36fdec7ec128d1de531f5b448ff1b42e`. |
| Identitas CORE, kepemilikan file, rekan/ketergantungan | Prompt tersimpan; `docs/progress/core.md` | Batas kerja dicatat. Implementasi mesin masih parsial pada satu crate numerik. |
| A.1 produk StatForge dan arsitektur Pure Rust + UniFFI + Android | `rust-core/stat-*`; kontrak di prompt tersimpan | Fondasi numerik Pure Rust mulai ada di `stat-linalg`; belum ada engine lengkap, UniFFI, atau integrasi Android. |
| A.2 tiga peran dan label agen | Prompt tersimpan; `docs/requests/from-core/` | Label yang diperlukan tidak ada saat audit; komunikasi lintas-agen memakai fallback file. |
| A.3 otonomi, progres/bukti, blocker, pelaporan jujur | `docs/progress/core.md`, `docs/blockers/core.md`, file ini | Bukti audit dicatat. Tugas dilanjutkan hingga toolchain memungkinkan; tidak ada klaim tes lulus. |
| A.4 kepemilikan jalur | `rust-core/**`, `docs/literature/**`, `docs/adr/CORE-*`, `docs/progress/core*.md`, `docs/blockers/core.md`, `docs/requests/from-core/**` | Perubahan yang ditulis CORE berada di jalur CORE. File APP/PLATFORM yang kini ada masuk lewat fast-forward PR mereka ke `main`; CORE tidak mengeditnya. |
| A.5 Git, branch, commit/push/PR | Branch aktif `arena/d83567af-statistik-sikikaaaa`; `docs/progress/core.md` | Prefix `agent-core/` tidak dapat dipakai karena branch sesi terkunci. Commit `e4e00f9`, `0df90ca`, dan `358a884` dipush; PR #1 MERGED di `8c693d1`; PR #5 adalah draft dengan guard pass. Branch aktif tetap digunakan. |
| A.6 issue dan request non-blocking | `docs/requests/from-core/20261216T113154Z-to-platform-license-policy.md` | Permintaan lisensi dikirim sebagai fallback karena label `for:platform` tidak tersedia. Tidak menunggu respons untuk audit yang bisa dilanjutkan. |
| A.7.1 `engine_info`, katalog, sample, `Session`, dataset, undo/redo, validasi, metode, script, model/proyek, ekspor, `Job`/cancel, error FFI | `rust-core/stat-ffi/`, `stat-data/`, `stat-engine/`, `stat-lang/` | Belum diimplementasikan atau diuji; C1 terblokir oleh ketiadaan Rust/Cargo dan verifikasi UniFFI. |
| A.7.2 Kotlin `EngineGateway`/`EngineSession`/`EngineJob` | `android-app/engine-api/src/main/kotlin/id/statforge/engine/api/EngineGateway.kt` (APP) | Antarmuka tersedia setelah merge PR APP #3; dibaca untuk kontrak, tidak diedit CORE. Jembatan implementasi masih milik PLATFORM. |
| A.7.3 bentuk JSON DatasetInfo, Rows, Request, Model, Result/blok | `stat-data` dan `stat-engine`; tes kontrak `stat-ffi` | Belum ada serializer/validator/test; seluruh bentuk masih kontrak dokumen. |
| A.7.4 katalog metode dengan status `implemented`/`planned` dan metadata | `rust-core/stat-engine/` | Belum ada katalog. Belum ada metode yang diklaim `implemented`. |
| A.7.5 `validate_request`/Smart Variable Type Guard | `rust-core/stat-engine/` atau `stat-data/`; tes kontrak | Belum ada implementasi atau bukti. |
| A.7.6 skema error manusiawi `E_*` dan `catch_unwind` FFI | `rust-core/stat-ffi/`; tes kontrak | Belum ada implementasi atau bukti. |
| A.7.7 empat sample dataset deterministik tertanam | `rust-core/stat-data/` | Belum dibuat. |
| A.8 seluruh ID metode general/econ/causal/SEM/script | Katalog `rust-core/stat-engine/`; registry di prompt tersimpan | Seluruh ID belum dipetakan ke implementasi/status katalog. |
| A.9 target Android/16 KB, lisensi, zero-stub, determinisme, bahasa, atribusi | `rust-core/.cargo/config.toml`, tes/build; ADR; `docs/literature/` | Konfigurasi linker 16 KB tersedia tetapi belum diuji. Masalah lisensi root diajukan ke PLATFORM. Belum ada metode, tes determinisme, atau audit dependensi. |
| A.10 perubahan kontrak aditif dan forward-compatible | Kontrak dalam prompt tersimpan; tes kontrak `stat-ffi` | Belum ada kode konsumsi/produsen atau tes. Tidak ada amandemen yang dibuat. |
| A.11 penyesuaian sandbox/lingkungan cloud | `docs/adr/CORE-0001-arsitektur.md`, `docs/blockers/core.md` | Toolchain/NDK/R dan batas registry didokumentasikan; tidak ada emulator/toolchain untuk verifikasi. |
| B.1 batas misi CORE | Prompt dan matriks ini | Batas dicatat; tidak ada perubahan di area APP/PLATFORM. |
| B.2 workspace lima crate dan konfigurasi `.cargo` | `rust-core/Cargo.toml`, `stat-linalg/`, empat crate berikutnya, `.cargo/config.toml` | Workspace Cargo ada, tetapi saat ini baru memiliki anggota `stat-linalg`; empat crate lainnya belum dibuat. Manifest/config diparse dengan `tomllib`, bukan Cargo. |
| B.3 linalg, ARM64, dekomposisi/residu, rank-deficient, ChaCha20Rng, threading, panic, edge cases | `rust-core/stat-linalg/src/lib.rs`; kelak `stat-ffi/` dan proptest | Matrix, transpose/multiply, column-normalized Householder thin QR, rank/non-finite errors, dan least-squares diimplementasikan; 6 tes unit ditulis. Tree-sitter syntax parse 0 error dan Python mirror sanity-check sesuai, tetapi Rust belum dikompilasi/test. SVD/Cholesky/Eigen, ARM64, ChaCha20, thread cap, FFI panic capture, dan adversarial suite belum ada. |
| B.4 mesin data: format, manipulasi, undo/redo, 100k baris, empat sampel | `stat-data/`; tes I/O dan performa | Belum diimplementasikan. Pemilihan crate/parser menunggu audit registry/lisensi. |
| B.5 profil `spss`/`stata`/`eviews`/`smartpls`/`neutral` | `stat-engine/` dan `docs/literature/` | Belum ada profil atau dokumentasi perbedaan numerik. |
| B.6 seluruh metode statistik, ekonometrika, kausal, SEM dan skrip | `stat-engine/`, `stat-lang/`, literatur dan tes known-answer | Belum ada implementasi. Semua metode harus tetap `planned` sampai benar-benar nyata. |
| B.7 riset jurnal, rumus, DOI terverifikasi, koreksi metode klasik | `docs/literature/<modul>.md` | Belum dimulai; tidak ada DOI/sitasi yang diklaim telah diverifikasi. |
| B.8 fmt, clippy, test, proptest, edge cases, NIST, oracle, FFI, benchmark | Tes crate/workspace dan CI; `docs/progress/core.md` | Tes guard PLATFORM 3/3 lulus; GitHub Guard PR #5 lulus 6 detik; parser syntax Rust melaporkan 0 error. Tes angka di Python hanya mirror independen. `cargo fmt/clippy/test`, proptest, NIST, oracle, FFI, dan benchmark CORE belum dijalankan karena Cargo/Rust/NDK tidak tersedia. |
| B.9 fallback tanpa oracle/APP/PLATFORM | `docs/progress/core.md`, `docs/requests/from-core/` | Tidak ada fixture oracle/agen lain yang dibutuhkan untuk audit ini; temuan lintas-agen memakai file fallback. Rust fallback tetap membutuhkan toolchain. |
| B.10 C0–C7 dan urutan fase | `docs/progress/core.md`, ADR, kode crate dan tes | C0 sebagian selesai; C1 dimulai dengan satu crate numerik tapi belum terverifikasi; C2–C7 belum dimulai. Tidak ada fase yang dinyatakan selesai tanpa bukti. |
| B.11 DoD 1 — semua entry point A.7.1 nyata dan diuji | `stat-ffi/` + tes kontrak end-to-end | Belum terpenuhi. |
| B.11 DoD 2 — setiap ID metode diimplementasikan atau blocker jujur | katalog `stat-engine/`, `docs/blockers/core.md` | Belum terpenuhi; katalog belum dibuat. |
| B.11 DoD 3 — semua gerbang B.8 hijau, Clippy bersih | workspace tests | Belum terpenuhi/tidak dapat dijalankan. |
| B.11 DoD 4 — presisi NIST/buku/fixture dan profil diuji | known-answer/oracle tests dan `docs/literature/` | Belum terpenuhi. Ada fondasi numerik yang belum dikompilasi dan sanity check Python independen; belum ada Rust known-answer/NIST/oracle/profile comparison. |
| B.11 DoD 5 — literatur dan referensi tiap model | `docs/literature/`, hasil `stat-engine/` | Belum terpenuhi; tidak ada model/metode. |
| B.11 DoD 6 — `.so` ARM64 16 KB dan lisensi terbukti | build `stat-ffi`, `readelf`, audit dependency | Belum terpenuhi; linker belum tersedia dan kebijakan lisensi menunggu klarifikasi. |
| B.11 DoD 7 — traceability final, dua audit, laporan akhir | file ini dan `docs/progress/core.md` | Traceability diperbarui dan dua audit progres dilakukan setelah `stat-linalg` ditambahkan; **Completion Audit final belum dapat dinyatakan** karena DoD lain belum terpenuhi. |

## Completion Audit — dua putaran pemeriksaan progres

1. **Putaran 1 — cakupan setelah implementasi awal:** membaca ulang master prompt lengkap A.1–A.11 dan B.1–B.11; memetakan perubahan baru ke B.2/B.3 dan memperbarui status branch/PR serta antarmuka APP yang kini ada di `main`. Hasil: hanya fondasi satu crate numerik yang tersedia; seluruh API A.7.1, metode A.8/B.6, mesin data, riset, dan gerbang B.8 masih terbuka.
2. **Putaran 2 — audit klaim skeptis:** memeriksa setiap klaim terhadap file/perintah. Tree-sitter 0 syntax error hanya bukti parsing, bukan kompilasi/type-check Rust; sanity-check Python bukan tes Rust; tes guard yang lulus adalah tes PLATFORM. Enam tes Rust hanya tertulis, belum dijalankan. Tidak ada metode katalog yang diberi status `implemented`, dan tidak ada `todo!`, `unimplemented!`, atau `unsafe` di crate awal.

**Kesimpulan:** dua putaran audit progres ini selesai, tetapi pekerjaan CORE belum memenuhi DoD. Dokumen ini tetap traceability progres, bukan Completion Audit final.
