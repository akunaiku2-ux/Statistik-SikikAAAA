# TRACEABILITY CORE

Matriks persyaratan → pewujud → bukti. Berkas ini diperbarui setiap batas tugas; versi ini adalah matriks awal charter v2.0.0 (2026-12-19) dan **bukan** Completion Audit dua putaran (A.3.5).

Legenda bukti: **[berkas]** = dapat diperiksa langsung di repo; **[run]** = hasil GitHub Actions yang terekam di `docs/blockers/core.md` atau `docs/progress/core.md`; **[belum]** = belum ada bukti.

| Persyaratan | Pewujud | Bukti |
|---|---|---|
| A.0 simpan master prompt utuh | `docs/agents/core/MASTER_PROMPT.md` | [berkas] `cmp` terhadap lampiran = 0; 30 judul; penanda akhir; SHA-256 `68a5a1fc…f931` |
| A.0 kerangka memori kerja | `docs/progress/core/{LEDGER,JOURNAL,TRACEABILITY}.md` | [berkas] ketiga berkas ada dan diperbarui 2026-12-19 |
| A.4 kepemilikan jalur | tulisan sesi ini hanya di `rust-core/**`, `docs/adr/CORE-*`, `docs/agents/core/**`, `docs/progress/core/**`, `docs/blockers/core.md` | [berkas] daftar berkas pada commit sesi ini |
| A.5 Conventional Commits + trailer | commit `docs(core): …` / `feat(core/…)` dengan `Agent: core` | [berkas] `git log --format=%B` |
| A.7.1 permukaan FFI | `stat-ffi/src/lib.rs` (`engine_info`, `list_methods`, `list_sample_datasets`, `new_session`, `Session`, `Job`) | [berkas] definisi setiap entry point dan adapter `#[uniffi::…]`; [run] riwayat gates di `docs/blockers/core.md`. Provenance `git_sha` berasal dari `build.rs` (ADR `CORE-0020`) dan lulus pada exact-target `6324c3d`: Rust run [`50454079568`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50454079568) |
| A.7.3 bentuk data inti | `stat-engine` tipe hasil + `stat-ffi` mapper JSON | [berkas] `dataset_info_value`, `rows_window_value`, `method_result_value`; [run] gates terekam |
| A.7.4 katalog metode | `stat-engine/src/registry.rs` | [berkas] 121 ID P1 urut sesuai A.8, status jujur; P2 belum ada → `C-002.1` dialihkan |
| A.7.5 guard tipe | `Session::validate_request`, `collect_role_issues`, `ValidationIssue`, `FixAction`, `collect_column_diagnostics` | [berkas] `{ok, issues:[…]}` dengan banyak isu bersevel dan `fix` yang terisi (`make_dummies`, `change_measure`, `drop_zero_variance_column`, `drop_missing_rows`); ADR `CORE-0019`; [run] exact-target SHA `736f0d3`: Rust run [`50445966081`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50445966081) lulus format/Clippy/tests, contract run [`50445966017`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50445966017) lulus |
| A.7.6 galat manusiawi | `BridgeError`, adapter UniFFI `catch_unwind`, `Job::poll`; digest `docs/requests/from-core/20261216-to-platform-uniffi-abi-validation.md` | [berkas] kode `E_*` baku, pemetaan panic → `E_INTERNAL`, dan forwarding `BridgeException.Json.errorJson` terdokumentasi; `suggested_actions` belum diisi → `C-007.3` |
| A.7.7 sample tertanam | `stat-ffi/src/samples.rs`, `assets/samples/*.csv` | [berkas] 4 dari 6 ID (dan 7 quick template); 2 ID tambahan → `C-007.1` |
| A.9 larangan GPL/pustaka terlarang | tidak ada dependency selain `uniffi =0.33.0` dan `proptest =1.12.0` (dev) | [berkas] manifest kelima crate; [run] cargo-deny terekam sebagian di `docs/blockers/core.md` |
| B.4 struktur workspace | lima crate dengan nama tetap | [berkas] `rust-core/Cargo.toml` |
| B.5 fondasi numerik | `stat-linalg` QR + least squares + Cholesky + pengaman rank; `Job` pembatalan kooperatif | [berkas] `qr_decompose*`, `solve_least_squares*`, `cholesky_decompose*` (+ `CholeskyDecomposition::solve`), ADR `CORE-0001`; [run] exact-target `dd3dbf6`: Rust run [`50447163735`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50447163735) lulus format/Clippy/tests/NIST. Eigen simetris (`eigen_symmetric*`) lulus pada exact-target `9f26f12`: Rust run [`50449435693`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50449435693). SVD (`svd*`, `SvdDecomposition`) lulus pada exact-target `6641d5f`: Rust run [`50450710297`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50450710297). Deteksi rank (`rank*`, ambang eksplisit, suite adversarial) lulus pada exact-target `c8aabcf`: Rust run [`50452432784`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50452432784). |
| B.6 mesin data | `stat-data` + whitelist `dataset_apply` + history | [berkas] 13 operasi; ADR `CORE-0002`–`CORE-0017`; [run] gates terekam; codec Parquet/XLSX/SAV/DTA belum → `C-004`, `C-005` |
| B.6 sample dataset | lihat A.7.7 | [berkas] 4 ID |
| B.8 metode A.8 | — | Dialihkan ke agen A.8 (ADR `CORE-0018`); status metode tidak diklaim oleh sesi ini |
| B.10 gerbang tes | workflow `ci-rust`, `ci-contract`, `ci-oracle` | [berkas] `.github/workflows/*.yml`; [run] riwayat di `docs/blockers/core.md` |
| B.11 GitHub-first | seluruh build/test lewat Actions | [berkas] `JOURNAL.md` 2026-12-19 mencatat toolchain lokal tidak tersedia |
| B.13 antrean tugas | `LEDGER.md` | [berkas] C-001…C-054 dengan status dan bukti |
| B.14 DoD | — | Tidak dapat dinyatakan lulus: B.14 butir 2 dan bagian metode butir 5 dialihkan; lihat catatan di `LEDGER.md` |
| 16 KB alignment `.so` | `.cargo/config.toml` rustflags `max-page-size=16384` | [berkas] konfigurasi ada; [belum] pemeriksaan ELF di CI |
