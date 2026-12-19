# Status StatForge

Status dibuat dari sumber local; "tidak tersedia" bukan berarti lulus.

## CORE

[Progress lengkap](progress/core.md)

Ringkasan terbaru dari entri bertanggal (up to 500 characters): Melanjutkan secara berurutan setelah summary: `general.descriptives.explore` sekarang memiliki dispatch engine neutral, role numerik `variables`, tabel summary, histogram equal-width dengan opsi `histogram_bins` tervalidasi (1–64, default 8), serta chart normal Q-Q dengan referensi garis kuartil. Chart block v1 kini menjadi bagian `ResultBlock` dan diserialisasi oleh FFI; output grafik menolak nilai antara non-finite, memvalidasi jumlah bin histogram hingga 64 dan membatasi plot Q-Q hingga...
Rincian ledger agen:
- Tugas: DONE: 7; IN_PROGRESS: 0; BLOCKED_EXTERNAL: 31; belum dimulai: 15; total: 53.
- Aktif/terblokir: C-002.1 Entri katalog P2 (±161 ID) [BLOCKED_EXTERNAL]; C-006.1 Operasi `impute*` (P2) [BLOCKED_EXTERNAL]; C-008 Metode P1: deskriptif, asumsi, crosstabs [BLOCKED_EXTERNAL]; C-009 Metode P1: t-test & nonparametrik [BLOCKED_EXTERNAL]
Entri terbaru: 2026-12-19 — C-003.2 eigen simetris selesai; format trailer commit di gate baru

## APP

[Progress lengkap](progress/app.md)

Ringkasan terbaru dari entri bertanggal (up to 500 characters): - Fase aktif: A2 Data Studio, satu kebutuhan pada satu waktu. Subbagian grid paging untuk dataset sintetis 100.001×30 diperiksa: `jumpToLargeDatasetRowShowsRequestedRowWithBoundedWindow` mencari baris 99.999 dengan request terbatas 50 baris × 10 kolom; `WindowPagingTest.largeWideDatasetRequestsOnlyBoundedRowAndColumnWindows` menguji batas dan halaman. Exact target code `981b45a` menjalankan full instrumentation 50289710643 (97/0/0/0 XML records, x86_64 hardware-KVM); nama test paging tidak...
Rincian ledger agen:
- Tugas: DONE: 14; IN_PROGRESS: 1; BLOCKED_EXTERNAL: 0; belum dimulai: 25; total: 40.
- Aktif/terblokir: A-015 Data Studio: grid [IN_PROGRESS]
Entri terbaru: 2026-12-16 — A-013 closed; A-014 started

## PLATFORM

[Progress lengkap](progress/platform.md)

Ringkasan terbaru dari entri bertanggal (up to 500 characters): Initial audit: eight Draft 2020-12 schemas cover catalog, dataset-info, errors, job-poll, request, result, rows-window, and validation response. Existing self-tests validate schema structure but only four broad payload behaviors; P-008 will map the Charter A.7.3–A.7.6 requirements to regression coverage before any schema edits.
Rincian ledger agen:
- Tugas: DONE: 6; IN_PROGRESS: 1; BLOCKED_EXTERNAL: 2; belum dimulai: 23; total: 32.
- Aktif/terblokir: P-003 Pengaturan repo, label, templat, berkas akar [BLOCKED_EXTERNAL]; P-008 Skema kontrak [BLOCKED_EXTERNAL]; P-009 Modul engine-bridge [IN_PROGRESS]
Entri terbaru: 2026-12-19 — P-009 exact hosted bridge acceptance evidence

## Katalog

Katalog runtime dari probe tidak tersedia.
Sumber registri: 121 metode; implemented: 3; planned: 118.
Static fallback, not runtime-probe evidence; source SHA-256 `registry.rs`: `fa8914c3001fb2b2f579f89d2ac707e26e53e973d00f1dedd440d02665bd7ca5`.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 6 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] Reconcile engine catalog with Charter A.8 (162 missing IDs)](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/246)
  - [\[CORE\] AGEN-1 master-prompt reconciliation — GitHub evidence 2026-12-18](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/197)
  - [\[AMEND\] Document additive dataset_info UniFFI surface](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/191)
  - [\[CORE\] Provide bootstrap implementation and 5000-replicate performance evidence](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/158)
  - [\[APP→CORE\] Contract and capability for model/project interoperability](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/55)
  - [\[CORE\] Expose tested UniFFI ABI for Android native bridge](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/22)
- for:app: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[AMEND\] Document additive dataset_info UniFFI surface](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/191)
- for:platform: 8 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] typos gate has no policy for Indonesian source strings](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/242)
  - [\[PLATFORM\] Contract catalog check is red because Charter A.8 now lists 283 IDs and the registry has 121](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/239)
  - [\[PLATFORM\] Reconcile the agent commit trailer format between charter and repository-quality](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/233)
  - [\[PLATFORM\] Align ownership gate with charter-owned APP progress directories](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/224)
  - [PLATFORM P-003 blocked: verify authority before changing repository license](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/220)
  - [\[PLATFORM\] Align ownership policy with CORE v2 prompt paths](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/219)
  - [\[PLATFORM\] Add bounded real-engine probe/oracle adapters for implemented P1 methods](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/218)
  - [\[AMEND\] Document additive dataset_info UniFFI surface](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/191)
