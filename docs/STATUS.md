# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

Ringkasan progres dari entri bertanggal terbaru (maks. 500 karakter): Melanjutkan dari baseline `3a47417f8ae74f3d2ce5f440d91a7b3e53ba03e4` pada branch Arena aktif. Lampiran master prompt Agen-1 telah disimpan verbatim sebagai `docs/progress/core-master-prompt.md`; `cmp` dengan file lampiran menghasilkan status 0. Kode pertama yang diperdalam adalah `general.descriptives.summary` (metode statistik pertama dalam urutan B.6). Sebelumnya summary hanya mencakup rerata, SD/SE, kuartil tipe 7, min/max, dan IQR. Sekarang implementasi juga mencakup skewness...
Ledger terstruktur agen tidak tersedia.
JOURNAL.md agen tidak tersedia.

## APP

[Progres lengkap](progress/app.md)

Ringkasan progres dari entri bertanggal terbaru (maks. 500 karakter): - Main `780b531` menggabungkan koreksi CORE: job skrip sekarang satu Result v1 berurutan dengan metadata asal, dan subset yang ada read-only; dokumen `docs/requests/from-core/20261216T142200Z-to-app-script-job-semantics.md` menyatakan `script.run.*` tetap planned. APP tetap mematuhi katalog dan **tidak** mengaktifkan eksekusi berdasarkan asumsi.
Ledger terstruktur agen tidak tersedia.
JOURNAL.md agen tidak tersedia.

## PLATFORM

[Progres lengkap](progress/platform.md)

Ringkasan progres dari entri bertanggal terbaru (maks. 500 karakter): PR #226 merged as `3968ec85a75c912048dcfbf7437881395d0602b1`. Exact final tested head `879c3d49e5bc4370e1a98cd9f89613c36c951009` passed hosted Guard/actionlint/ownership + repository-quality run `50448827737`, quick subset `50448827731`, and Rust `50448827728`. P-006 marked DONE. At the boundary, issue #220 remains OPEN; read-only repo settings match prior observed values after the recorded HTTP 403 write denial; GPL relicensing still has no documented rights-holder authorization. P-007 is...
Rincian ledger agen:
- Tugas: DONE: 5; IN_PROGRESS: 1; BLOCKED_EXTERNAL: 1; TODO: 25; total: 32.
- Aktif/terblokir: P-003 Pengaturan repo, label, templat, berkas akar [BLOCKED_EXTERNAL]; P-007 Charter/README/status [IN_PROGRESS]
Entri terbaru: 2026-12-19 — P-007 Charter/status audit progress

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.
Workflow oracle terakhir yang dibaca: run [50448937574](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50448937574) (success) pada SHA `3968ec85a75c912048dcfbf7437881395d0602b1`.
Ringkasan anotasi harness: Rust fixture harness counts: 18 methods, 180 not_implemented, 36 pass; planned cases are not numerical passes.
Berkas coverage method-level tidak tersedia untuk dibaca; angka harness tidak menggantikan laporan oracle per metode.

## Issue terbuka

- for:core: 6 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] AGEN-1 master-prompt reconciliation — GitHub evidence 2026-12-18](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/197)
  - [\[AMEND\] Document additive dataset_info UniFFI surface](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/191)
  - [\[CORE\] Define engine_info git_sha provenance for exact builds](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/190)
  - [\[CORE\] Provide bootstrap implementation and 5000-replicate performance evidence](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/158)
  - [\[APP→CORE\] Contract and capability for model/project interoperability](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/55)
  - [\[CORE\] Expose tested UniFFI ABI for Android native bridge](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/22)
- for:app: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[AMEND\] Document additive dataset_info UniFFI surface](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/191)
- for:platform: 5 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Align ownership gate with charter-owned APP progress directories](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/224)
  - [PLATFORM P-003 blocked: verify authority before changing repository license](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/220)
  - [\[PLATFORM\] Align ownership policy with CORE v2 prompt paths](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/219)
  - [\[PLATFORM\] Add bounded real-engine probe/oracle adapters for implemented P1 methods](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/218)
  - [\[AMEND\] Document additive dataset_info UniFFI surface](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/191)
