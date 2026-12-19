# APP Work Ledger

Charter source: `docs/agents/app/MASTER_PROMPT.md` (CHARTER v2.0.0). Tugas DONE memiliki implementasi, bukti CI, dan status PR yang tercatat; A-015 adalah satu-satunya tugas aktif. A-013 selesai melalui PR #99 dan A-014 melalui PR #230 (merge commit `d08d542b0523a9b3e59f2edd70a3e104dd3fd97a`); ini tidak menyatakan full A2 atau APP DoD selesai.

| ID | Tugas | Kriteria khusus | Status | Bukti / catatan audit |
|---|---|---|---|---|
| A-001 | Audit lingkungan & ADR-0001 | JDK/SDK/Gradle, kapabilitas CI & `gh`, versi AGP/Kotlin/Compose/Material3 **terverifikasi**, `compileSdk` yang dibutuhkan. | DONE | `docs/adr/APP-0001-arsitektur-dan-versi.md`; environment/build evidence in `docs/progress/app.md`. |
| A-002 | Studi desain: Orion-Store | `docs/design/references/orion-store.md` | DONE | `docs/design/references/orion-store.md`. |
| A-003 | Studi desain: compose-samples | `.../compose-samples.md` | DONE | `docs/design/references/compose-samples.md`. |
| A-004 | Studi desain: Material-3-Design-Kit | `.../material-3-design-kit.md` | DONE | `docs/design/references/material-design-kit.md`. |
| A-005 | Studi desain: Rhythm | `.../rhythm.md` | DONE | `docs/design/references/rhythm.md`. |
| A-006 | Studi desain: getartcraft.com | `.../getartcraft.md` | DONE | `docs/design/references/getartcraft.md`; fallback/access limitations documented. |
| A-007 | Studi desain: storytold | `.../storytold.md` | DONE | `docs/design/references/storytold.md`. |
| A-008 | Sintesis bahasa desain | `docs/design/design-language.md` (token terpadu + alasan). | DONE | `docs/design/design-language.md`. |
| A-009 | Kerangka Gradle | settings (auto-include, kondisi `engine-bridge`), root, wrapper, properties, katalog versi, modul kosong yang kompilasi. `assembleDebug` hijau di CI. | DONE | Gradle project/build and historical hosted CI recorded in `docs/progress/app.md`. |
| A-010 | `engine-api` | Antarmuka A.7.2, model + parser JSON bertipe (toleran field tak dikenal), pemeta galat manusiawi, `EngineGatewayLoader`; tes terhadap fixture JSON. | DONE | `android-app/engine-api`; contract/parser and tests; hosted CI in progress docs. |
| A-011 | `core-designsystem` | `MaterialExpressiveTheme`, tipografi `tnum`, warna dinamis + akademik, AMOLED, komponen dasar. | DONE | `android-app/core-designsystem`; hosted Android build evidence in progress docs. |
| A-012 | `core-common` | Formatter angka APA, dispatcher, helper i18n (`values-in`/`values`). | DONE | `android-app/core-common`; unit-test and Android CI evidence in progress docs. |
| A-013 | Shell aplikasi | Activity edge-to-edge, navigasi adaptif (pill/`FloatingToolbar` vs rail + split-pane), Predictive Back, layar "mesin belum terpasang". | DONE | Source commit `1ff645571d49d68f3c89235e949adbd757d3f628`: exact-target run `50438383398` passed Android integration, debug release-flow, APK audit, and x86_64 hardware-KVM instrumentation (100 XML records passed, 0 failure/error/skipped). PR head `88f32b7f5f7c34bbb654d18c24d9939283d20165` also passed Android, guard, ownership, and runtime-license checks in runs `50446843045`/`50446843055`; `native-engine` was skipped and is not claimed. PR #99 merged as `f5f6d964465eb9b43da2c4a253b78998a0172629`. A2/APP DoD remain incomplete. |
| A-014 | Walking skeleton E2E | Sample → metode → Run → hasil, dengan fake pada tes; 4 workspace dapat dinavigasi dengan konten nyata; PR pertama kecil lebih awal bila memungkinkan. | DONE | `WorkspaceUiTest.sampleToResultAndAllWorkspaces` now checks sample row, real method catalog/template, Canvas construct creation/persistence, and Output result table around a fake-gateway run; `FakeGatewayFlowTest.sampleMethodValidationAndResult` remains JVM-only. Exact target `92aa72c9177e9ed215b0547ac185c675cb1ccbbf`: run `50448615038` passed app-integration, debug release-flow, APK audit, and x86_64 hardware-KVM instrumentation (100 XML records passed, 0 failure/error/skipped); PR checks passed Android, compile-test, native prerequisites, guard, actionlint, ownership, and runtime-license-audit. `native-engine` skipped, not claimed. PR #230 MERGED as `d08d542b0523a9b3e59f2edd70a3e104dd3fd97a`. A2 / APP DoD remain incomplete. |
| A-015 | Data Studio: grid | Grid 2D tervirtualisasi; `datasetRows` bounded-window tanpa memuat seluruh dataset ke JVM; uji >100.000 baris; kolom ID dan header tersemat. | IN_PROGRESS | Source and tests cover 50-row × 10-column requests, cache bounds, a synthetic 100,001×30 dataset, jump-to-row 99,999, sticky header and pinned ID column. Focused exact-target instrumentation passed in run `50449497238` (1/0/0/0 XML, x86_64 hardware-KVM). `DataGridFrameMetricsTest` on target `b17fb36d225edcf0d57b662b81f495302a84449a` passed in run `50452855584` (1/0/0/0 XML, x86_64 hardware-KVM); the results artifact was uploaded, but artifact/log downloads ended with EOF in this sandbox, so actual frame/heap values remain unreviewed. It is diagnostic only: no FPS/heap threshold was asserted and no physical-device/120-Hz evidence exists, so A-015 remains IN_PROGRESS. Draft PR #236 tracks this audit; ownership, quality and Android-related checks now pass on the tested head, with `native-engine` skipped.
| A-016 | Data Studio: inspector | `ModalBottomSheet`, sparkline, missing, ubah Measure. | TODO | `ColumnInspector.kt` and inspector UI tests exist; evidence in exact suite run `50435783055`. Acceptance not formally closed. |
| A-017 | Data Studio: operasi | Compute/Recode/Filter/Split/Weight/labels/user-missing + Undo/Redo. | TODO | Exact real-JNI set_measure → undo → redo test passed in run `50435783055`; preserved as existing evidence, not active until preceding tasks close. PR #99 merged as `f5f6d964465eb9b43da2c4a253b78998a0172629`. |
| A-018 | Data Studio: I/O | SAF impor/ekspor semua format, sample 1-ketuk. | TODO | SAF selected CSV round-trip passes run `50369514345`; all-format I/O requirement remains TODO. |
| A-019 | Analyze: katalog | Pencarian, grup, `planned` nonaktif, `priority`. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-020 | Analyze: pemetaan & opsi | Sheet variabel generik, form opsi generik, Guided/Expert. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-021 | Analyze: Guard, profil, Run | `validate_request`, chip `fix`, `ButtonGroup` profil, progres, batal. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-022 | Analyze: Script Console | `.do/.sps/.prg`, snippet bar, `runScript`. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-023 | Output: kartu & tabel | Kartu editorial lipat/bandingkan, tabel APA `tnum`. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-024 | Output: referensi metode | "Method & Journal Reference", `why_id/why_en`, DOI. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-025 | Output: kerangka grafik | Renderer `line/band/points/bars/step`, crosshair tooltip, `generic`. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-026 | Output: grafik khusus | event_study, qq, scree, roc, km, irf, fevd, volatility, cusum, ipma, forest, funnel, dendrogram, margins, rdd, forecast. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-027 | Output: ekspor | `exportTable` (LaTeX/CSV/HTML), penulis SVG, PNG HD. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-028 | Canvas: dasar | Pan/zoom, dot-grid, konstruk, panah. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-029 | Canvas: konstruk lanjut | Reflective/Formative/Composite, Higher-Order, Bezier, moderasi, Auto-Layout. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-030 | Canvas: hasil & persistensi | Badge `model_result`, penanda warna, `modelImport`, `projectSave/Open`, auto-save, Undo/Redo. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-031 | Verifikasi 6 hukum UX | Tes untuk setiap hukum, termasuk 3-ketukan. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-032 | Haptik, a11y, lokalisasi | Haptik, TalkBack, skala font, `values-in`/`values`, AMOLED. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-033 | Tablet/DeX | Split-pane, rail, resize. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-034 | Performa & ukuran | Grid 100k × 30, grafik 5.000 titik, ukuran APK, profil memori. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-035 | Tes UI end-to-end | Compose UI/Robolectric lengkap, tanpa teks terpotong. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-036 | Audit lisensi & kebersihan | Dependensi Gradle permisif; hapus kode mati; patuh A.12. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-037 | Integrasi mesin nyata | Bila `engine-bridge` ada di `main`: jalankan alur nyata dan catat; jika belum ada, tetap `TODO` dan ulangi di setiap batas tugas sampai tersedia (tidak memblokir tugas lain karena bergantung pada keberadaan, bukan pada kegagalan; lihat catatan di bawah). | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-038 | Completion Audit putaran 1 | A.3.5 poin 14. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-039 | Completion Audit putaran 2 | idem. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |
| A-040 | `FINAL_REPORT.md` | A.3.5 poin 15; pesan akhir ke manusia. | TODO | Belum memenuhi acceptance yang dapat dibuktikan; urut sesuai B.9. |

## Serialisasi dan batas klaim

- Hanya A-015 berstatus `IN_PROGRESS`; A-016–A-040 tetap `TODO` sampai acceptance serial sebelumnya ditutup.
- A-018 dicatat TODO karena bukti SAF terpilih hanya membuktikan round-trip CSV, bukan seluruh format yang diminta.
- Bukti A-017 di emulator x86_64 hardware-KVM tidak setara perangkat ARM64 fisik, dan tidak menutup seluruh operasi Data Studio.
- A-038 sampai A-040 tidak boleh dimulai sebelum tugas sebelumnya ditutup dan DoD ditinjau; dua Completion Audit dan `FINAL_REPORT.md` belum dikerjakan.
- PR #99 dan PR #230 telah MERGED; Issue #209 CLOSED, sedangkan #224 masih OPEN untuk ditutup oleh PLATFORM. Status ledger bukan deklarasi product DoD selesai.
