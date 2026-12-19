# LEDGER CORE

**Charter:** v2.0.0 (`docs/agents/core/MASTER_PROMPT.md`, SHA-256 `68a5a1fcda8eb5afadef32503fbaa2c57e06404a964bb74758f01a811e61f931`).
**Diperbarui:** 2026-12-19 (UTC).
**Aturan:** hanya satu tugas `IN_PROGRESS` dalam satu waktu; tugas dikerjakan berurutan (A.3.2). Status yang dipakai: `TODO`, `IN_PROGRESS`, `DONE`, `BLOCKED_EXTERNAL`.

## Cakupan sesi ini (direktif pemilik, 2026-12-19)

Pemilik mengalihkan **seluruh penulisan kode metode statistik A.8 (283 ID: ±122 P1 dan ±161 P2)** — termasuk dispatch engine per metode, entri katalog per metode, fixture oracle per metode, dan dokumentasi literatur per metode — kepada agen A.8 terpisah (ADR `CORE-0018`). Konsekuensinya:

- Sesi CORE ini **tidak menulis** implementasi metode statistika, tidak mengubah `stat-engine` untuk metode, dan tidak mengubah status `planned`/`implemented` milik metode.
- Seluruh mandat CORE lainnya tetap berjalan: aljabar linear, mesin data, I/O format, interpreter skrip, lapisan FFI/UniFFI, katalog-kontrak non-metode, gerbang kualitas non-metode, audit, dan pelaporan.
- Tugas yang **seluruh** kriteria selesainya hanya dapat dipenuhi lewat kode metode A.8 ditandai `BLOCKED_EXTERNAL` dengan bukti delegasi. Tugas campuran dipecah menjadi sub-tugas (`ID.n`) agar bagian non-metode tetap dapat diselesaikan serial.
- `BLOCKED_EXTERNAL` di sini berarti "dialihkan ke agen lain atas keputusan pemilik", bukan "tidak dapat dikerjakan". Tugas tersebut ditinjau ulang di setiap batas tugas; bila direktif berubah, status kembali ke `TODO`.

## Tugas

| ID | Tugas | Kriteria selesai (acceptance) | Status | Bukti |
|---|---|---|---|---|
| C-001 | Audit lingkungan & ADR-0001 | Toolchain, kapabilitas `gh`/CI, pilihan linalg/UniFFI, strategi 16 KB terdokumentasi di ADR `CORE-0001` | `DONE` | `docs/adr/CORE-0001-arsitektur.md`; audit sesi 2026-12-19 di `JOURNAL.md` (tanpa `cargo`/`rustc`/NDK lokal; `gh` terautentikasi sebagai pemilik repo; 13 workflow tersedia, 7 di antaranya `workflow_dispatch`). Keputusan dependency untuk codec I/O baru diambil sebagai langkah pertama C-004/C-005 sesuai A.9 (anti-halusinasi per dependency). |
| C-002 | Walking skeleton | 5 crate; permukaan A.7.1 berfungsi; katalog memuat ID registri dengan status jujur; PR CI berjalan | `DONE` | `rust-core/{stat-linalg,stat-data,stat-engine,stat-lang,stat-ffi}`; `stat-ffi` mengekspos seluruh entry point A.7.1 (`engine_info`…`export_table`, `Session`, `Job`); `stat-engine/src/registry.rs` memuat 121 ID P1 dengan status jujur; riwayat run terekam di `docs/blockers/core.md`. Sisa: entri katalog P2 → C-002.1. |
| C-002.1 | Entri katalog P2 (±161 ID) | Seluruh ID P2 A.8 muncul sebagai `planned` di `list_methods` | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8 (ADR `CORE-0018`); pemetaan P1 ada di `docs/blockers/core-method-registry.md`. |
| C-003.1 | `stat-linalg`: Cholesky | Faktor `A = L Lᵀ`, penyelesaian substitusi, penolakan input tak-simetris/indefinit | `DONE` | `Matrix::cholesky_decompose*`, `CholeskyDecomposition::solve`, galat `NotSquare`/`NotSymmetric`/`NotPositiveDefinite`; tiga tes deterministik + `proptest` benih `20261219`. Exact-target SHA `dd3dbf6061240a6a2518583cf56ace554bec25ec`: Rust run [`50447163735`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50447163735) lulus format, Clippy `-D warnings`, seluruh workspace tests, dan perbandingan NIST. |
| C-003.2 | `stat-linalg`: eigen simetris | Nilai/vektor eigen matriks simetris dengan uji residu `‖Av − λv‖∞ < 1e-10` | `DONE` | `Matrix::eigen_symmetric*`, `EigenDecomposition` (nilai urut menurun, vektor sebagai kolom), galat `NotConverged`; empat tes + `proptest` benih `20261220`. Exact-target SHA `9f26f12a61dc13676acbd110ee84522e5260de81`: Rust run [`50449435693`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50449435693) lulus format, Clippy `-D warnings`, seluruh workspace tests, NIST, `cargo-deny`; `repository-quality` run [`50449435740`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50449435740) lulus. |
| C-003.3 | `stat-linalg`: SVD | SVD (atau dekomposisi nilai singular) dengan uji residu dan `proptest` | `DONE` | `Matrix::svd*`, `SvdDecomposition` (nilai singular menurun, vektor kiri/kanan ortonormal), Jacobi satu sisi dengan pertukaran sisi untuk input lebar, pelengkapan basis kanonik di luar rank numerik, galat `NotConverged`/`NonFiniteInput`/`Cancelled`; sembilan tes + `proptest` benih `20261221`. Exact-target SHA `6641d5f71e5e155bca44beb6309a80168781cd13`: Rust run [`50450710297`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50450710297) lulus format, Clippy `-D warnings`, seluruh workspace tests, NIST, `cargo-deny`; `repository-quality` run [`50450710406`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50450710406) lulus. |
| C-003.4 | `stat-linalg`: deteksi rank & suite residu | Deteksi rank eksplisit untuk desain kolinear/hampir singular, suite `proptest` dan adversarial | `DONE` | `Matrix::rank`/`rank_with_tolerance`/`rank_cancellable`, ambang bawaan `ε · max(m, n) · σ_max`, galat baru `InvalidTolerance`; lima tes adversarial (kolinear eksak, tilt `1e-9`, kolom nol/kosong, Hilbert 8x8, ambang tidak valid + pembatalan) dan `proptest` benih `20261222`. Exact-target SHA `c8aabcf9d1dd9465da3e083023b3da1bfe5d889f`: Rust run [`50452432784`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50452432784) lulus format, Clippy `-D warnings`, seluruh workspace tests, NIST, `cargo-deny`; `repository-quality` run [`50452432801`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50452432801) lulus. Job `schema` merah karena selisih Charter A.8 (283 ID) versus registry (121 ID) milik jalur A.8 — lihat `docs/blockers/core.md` bagian 4 dan Issue #239. |
| C-004 | I/O tabular | CSV/TSV/Parquet/XLSX (inferensi tipe, missing, encoding, delimiter, tanggal) | `TODO` | CSV/TSV berjalan (codec tulisan tangan, ADR `CORE-0002`) dengan riwayat run di `docs/blockers/core.md`; Parquet dan XLSX belum ada. Langkah pertama: ADR kepemilikan dependency/format. |
| C-005 | I/O statistik | SPSS `.sav/.zsav`, Stata `.dta` (value labels, user-missing, tipe, ekspor) | `TODO` | Belum ada; `dataset_open` mengembalikan `E_FILE_FORMAT_UNSUPPORTED` untuk format ini. |
| C-006 | Manipulasi data | Parser ekspresi, compute/recode/filter/split/weight/measure/labels/missing/sort/dummies/edit_cell, undo/redo, `dataset_rows`, `column_profile` | `DONE` | Semua operasi di whitelist `dataset_apply` ada di `stat-ffi/src/lib.rs`; ADR `CORE-0006`–`CORE-0015`, `CORE-0017`; riwayat run di `docs/blockers/core.md`. `impute*` bertanda P2 → dialihkan (C-006.1). |
| C-006.1 | Operasi `impute*` (P2) | Operasi imputasi data | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8 (ADR `CORE-0018`). |
| C-007.1 | Sample dataset tertanam | 6 ID A.7.7 tertanam deterministik | `TODO` | 4 ID A.7.7 ada (`stat-ffi/src/samples.rs`, `assets/samples/*.csv`); `sample.regional_kabkota_panel` dan `sample.meta_analysis_effects` belum ada. |
| C-007.2 | Guard A.7.5 | `validate_request` mengembalikan banyak isu bersevel, saran `fix.action_id`, diagnostik data (varians nol, semua hilang, tipe/measure) | `DONE` | `collect_role_issues` + `ValidationIssue`/`FixAction` di `stat-ffi/src/lib.rs`; ADR `CORE-0019`; lima tes baru. Exact-target SHA `736f0d37c8aa1eaec2ac9b5c0e478797493e5cbe`: Rust run [`50445966081`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50445966081) lulus format, Clippy `-D warnings`, seluruh workspace tests, NIST, dan cargo-deny; contract/schema run [`50445966017`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50445966017), quick oracle [`50445966030`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50445966030), Android [`50445966080`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50445966080) lulus; `native-engine` skipped. |
| C-007.3 | Katalog `E_*` + saran aksi galat | `error_json.suggested_actions` terisi pada galat yang dapat dipulihkan | `TODO` | `BridgeError` menyimpan `suggested_actions` tetapi pemanggil belum mengisinya. |
| C-007.4 | `export_table` | LaTeX booktabs, CSV, HTML | `DONE` | `stat-ffi::Session::export_table` + tes format/penolakan format tak didukung. |
| C-008 | Metode P1: deskriptif, asumsi, crosstabs | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8 (ADR `CORE-0018`); `general.descriptives.summary`/`explore` sudah `implemented` dari sesi sebelumnya, `general.crosstabs.association` dikerjakan di PR #208 oleh agen A.8. |
| C-009 | Metode P1: t-test & nonparametrik | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-010 | Metode P1: ANOVA & post-hoc | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-011 | Metode P1: korelasi & reliabilitas | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-012 | Metode P1: reduksi dimensi & cluster | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-013 | Metode P1: OLS lengkap | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8; OLS dasar ada dari sesi sebelumnya. |
| C-014 | Metode P1: logit & ordinal | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-015 | Metode P1: GLM & mixed | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-016 | Metode P1: survival | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-017 | Metode P1: TS akar unit, filter, lag | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-018 | Metode P1: ARIMA, ARDL | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-019 | Metode P1: kointegrasi & VAR | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-020 | Metode P1: GARCH | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-021 | Metode P1: diagnostik & evaluasi | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-022 | Metode P1: panel dasar | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-023 | Metode P1: HDFE | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-024 | Metode P1: IV & GMM | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-025 | Metode P1: mikro & pasca-estimasi | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-026 | Metode P1: DiD bertahap | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-027 | Metode P1: kausal lain | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-028 | Metode P1: PLS-SEM inti | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-029 | Metode P1: PLSc & bootstrap | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-030 | Metode P1: prediksi & lanjutan PLS | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-031 | Metode P1: segmentasi & invariansi | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-032 | Metode P1: CB-SEM | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-033 | Model & proyek | `model_import (.splsm, .wf1 dasar)`, `project_save/open (.sforge)` | `TODO` | Subset `.splsm` struktural (v1.0), `.sforge` JSON-only ZIP32, dan `request.model` validasi ada (ADR `CORE-0013`); `.wf1` dan `.sforge` ber-Parquet (B.4) belum. |
| C-034 | `stat-lang` | Transpiler `.do/.sps/.prg`, `run_script` | `TODO` | `stat-lang` memuat subset baca-saja (summary/OLS); ADR `CORE-0001` butir 10. Cakupan bahasa dan dispatch metode dialihkan ke agen A.8 sepanjang menyangkut metode. |
| C-035 | Konsolidasi profil | Tes lintas-profil dan dokumentasi perbedaan | `BLOCKED_EXTERNAL` | Perbedaan profil hanya bermakna setelah metode tersedia; dialihkan ke agen A.8. Bagian non-metode (dokumentasi kontrak profil) tetap in-scope dan akan dikerjakan bersama C-033/C-034. |
| C-036.1 | Gerbang P1 non-metode | Performa 100k×30, fuzz/`proptest` diperluas, `cargo deny` bersih, rustdoc lengkap | `TODO` | Sebagian terekam di `docs/blockers/core.md`; benchmark 100k×30 dan bootstrap 5.000× belum ada. |
| C-036.2 | Gerbang P1 metode | Seluruh metode P1 `implemented` + oracle | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8. |
| C-037 … C-050 | Metode P2 (regresi, count, multivariat, inferensi, TS, panel, spasial, regional, DiD, sintetis, kausal, SEM) | Metode A.8 | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8 (ADR `CORE-0018`). |
| C-055 | Provenance `engine_info().git_sha` (Issue #190) | `git_sha` tidak pernah `"unknown"` pada build CI, atau mekanisme pengisiannya terdokumentasi dan diuji | `DONE` | `rust-core/stat-ffi/build.rs` mengisi `STATFORGE_GIT_SHA`/`STATFORGE_GIT_SHA_ORIGIN` dengan presedensi `GIT_SHA` eksplisit (wajib 40 heksadesimal) → `git rev-parse HEAD` → `unknown`; `SOURCE_SHA`/`SOURCE_SHA_ORIGIN` diekspos dan `git_sha` memakai nilai itu; ADR `CORE-0020`; dua tes (JSON `engine_info` dan kasus build dari checkout). Exact-target SHA `6324c3d3a0b1b9060f9fb32b039a425b81bdb72b`: Rust run [`50454079568`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50454079568) lulus format, Clippy, seluruh workspace tests, NIST, `cargo-deny`; `repository-quality` run [`50454079598`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50454079598), Android [`50454079573`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50454079573), compile-test [`50454079611`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50454079611) lulus. `schema` tetap merah karena Issue #239. |
| C-056 | Bukti ABI untuk Issue #22 | Nama ekspor, pemetaan integer/nullable, dan siklus `Session`/`Job` terdokumentasi untuk PLATFORM | `IN_PROGRESS` | ABI sudah ada dan teruji di host (riwayat di `docs/blockers/core.md`); Issue #22 tetap terbuka untuk gerbang JNI/perangkat milik PLATFORM. CORE perlu menulis ringkasan kontrak yang bisa dipakai PLATFORM tanpa menebak. |
| C-057 | Bootstrap 5.000 replikasi (Issue #158) | Metode `sem.pls.bootstrap` dan benchmark 5.000 replikasi | `BLOCKED_EXTERNAL` | Dialihkan ke agen A.8 (ADR `CORE-0018`); `qa/perf` PLATFORM mencatat benchmark belum dapat dijalankan. |
| C-051 | Pengerasan akhir | Performa ulang, ukuran biner, ASan/Miri, dokumentasi literatur final | `TODO` | Belum dimulai; bergantung pada C-003/C-004/C-005 dan gerbang C-036.1. |
| C-052 | Completion Audit putaran 1 | A.3.5 poin 14 | `TODO` | Belum; menunggu seluruh tugas non-delegasi selesai. |
| C-053 | Completion Audit putaran 2 | A.3.5 poin 14 | `TODO` | Belum. |
| C-054 | `FINAL_REPORT.md` | A.3.5 poin 15 + pesan akhir | `TODO` | Belum. |

## Definition of Done yang tidak dapat dipenuhi dalam cakupan ini

B.14 butir 2 ("setiap ID P1 `implemented`") dan butir 5 untuk bagian metode bergantung pada agen A.8. Karena itu `FINAL_REPORT.md` akan menyatakan DoD mana yang terpenuhi oleh CORE non-metode, mana yang dialihkan, dan mana yang tertahan. Klaim "selesai" tidak akan dibuat untuk bagian yang dialihkan.
