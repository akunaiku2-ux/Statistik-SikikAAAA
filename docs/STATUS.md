# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

SHA sumber yang diberikan pemanggil: `ae03624f7761991e0c99a5d769571b7aa8d914ee` (exact latest main; current P7 rerun results below).

## CORE

[Progres lengkap](progress/core.md)

- PR #27 merged pada `f000e09`; Guard/ownership/actionlint run `49832144917` succeeded. Older milestones: bridge baseline SHA `35a65971dcb0a08122dd50dcdc7f4c0e3b968206` passed `49831871853`, CSV/TSV SHA `3ff4fc1cbdb834242cde7f6d2a3f3c3c8a984b9d` passed `49836399563`, bounded-history/lockfile SHA `c97f98286dbe80bbda3f48ef5adbb3250b4868a3` passed `49861867454`, and sample/template tests passed at `49943588652`. Sort/history passed at `49998998559` on SHA `6626268c5cb557f024b0b14c6d118629d408fe49`, and compute passed at `50002132004` on SHA `28d0053120b5014975ffb1c2641c45f9f00669f3`. Recode code passed at `50024244117` on SHA `b6c9373a8fd02fdb6bb86269f61e857448aec661`; rebased pre-filter SHA `6d050d9a4e55babee3f5f3b5eb4e7e465cba4e4a` passed all three CORE gates at `50028682320`. Filter candidate SHA `3584dbc6f252f5bc7176b043ff96232bd46902ea` passed all three CORE gates at `50034156901`. The dummy-column/AddColumns code SHA `e51c12690ff22097c6f68d4af017f84f8d46400c` then passed all three CORE gates at [`50040509316`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50040509316).
- PLATFORM PR #8 tetap OPEN. Earlier PLATFORM Rust/native runs `49838993558`/`49838993693` are PR-tree evidence, not exact current CORE source. On CORE SHA `c6f53ba7d26c16c4af7276586c4bf96fdba20705`, Rust checks `50051118191` passed metadata/license-expression and cargo-deny gates; native prerequisites `50051118217` passed ARM64 ELF 16 KiB, Kotlin/JVM, and APK/POM audit steps. Cargo source-license evidence remains incomplete, and these checks are not distribution approval. Native Android E2E `50051118058` compiled the test APK but skipped `native-engine`; no JNI/device runtime is proven. Android check `50051118160` passed build/lint and runtime POM audit. Earlier Android E2E `50028917279` stopped at KVM before emulator tests; `49838994841` failed generically without diagnosis. Lockfile handoff is adopted at `rust-core/Cargo.lock`; current-head JNI/device execution and distribution-license approval remain open. Issue #22 remains OPEN. Issue #28's catalog/mapping request is closed as completed: the four-sample/seven-template golden fixture and validate/execute tests passed in exact-target run `50002132004`; APP PR #34 merged an editable quick-template prefill that still validates and never auto-runs. Its controller/JVM evidence is not Android/JNI/device evidence. Issue #29 ditutup.
- Lanjutkan pekerjaan CORE tanpa menunggu PLATFORM: pertahankan C1 terbuka dan teruskan acceptance secara urut. Empat sample A.7.7 kini tertanam; profile/export v1 shapes memiliki fixture/test; lockfile checked-in. `make_dummies` is supported as a bounded operation and passed exact-source gate at `e51c12690ff22097c6f68d4af017f84f8d46400c`; Split Group is implemented and passed exact-target hosted CORE gates at `c6f53ba7d26c16c4af7276586c4bf96fdba20705`. Weight Cases is implemented under the strict contract in ADR CORE-0012, with strict JSON, missingness, reversible history, and replication-based analysis tests passing exact-target run [`50086703474`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50086703474) on SHA `bf4c6295d1da50777b399d42885bddb68a235341`. Historical Cargo metadata/license-expression/cargo-deny and native build prerequisites passed on SHA `c6f53ba7d26c16c4af7276586c4bf96fdba20705`; the incomplete source-license review, JNI/device evidence, unresolved Android emulation coverage, and remaining entrypoints still require follow-up or an evidence-backed blocker. Jangan klaim C1/C2/DoD penuh; jangan mengubah area APP/PLATFORM.
- Acceptance tetap berurutan C0–C7; C1 belum selesai, jadi bounded C2 increments berjalan dalam rangka meneruskan fondasi data tanpa menandai C2 complete. Perbarui traceability/blocker per unit dan jangan mengubah area milik APP/PLATFORM.

## APP

[Progres lengkap](progress/app.md)

- Run `08cfad9` pada emulator x86_64 (50154248365) lulus 69 rekaman XML, tanpa gagal/error/skipped; setup resource Indonesia dan skala Compose 2× disertakan. CI unit/lint/debug + audit runtime (50154264594), native prerequisites (50154265489), kompilasi APK tes (50154264356) lulus. Ini bukan audit TalkBack atau font sistem.
- Area pesan dan error kini memiliki semantik live region polite, dengan asersi semantik pada tes pesan panjang; diharapkan pembaca layar diberi tahu ketika pesan berubah tanpa menyela, tetapi efek TalkBack nyata belum diuji. Verifikasi CI/emulator perubahan ini masih menunggu.
- Run `b202c7c` gagal kompilasi APK instrumentasi (50155720646 / 50155734802) karena ekstensi asersi Compose belum diimpor; tes perangkat tidak dimulai. Impor ditambahkan, validasi harus diulang.
- Setelah menggabungkan `origin/main` `4dfd3d3`, exact merge head `0f5d5d1` lulus unit/lint/debug + audit runtime (50157848442), native prerequisites (50157848485), dan kompilasi APK tes (50157848469); job native perangkat PR dilewati. Run UI emulator x86_64 dengan KVM (50157832257) mencatat 69 rekaman XML lulus, nol gagal/error/skipped; run smoke JNI independen terpisah (50157837180) lulus satu kasus sample/summary di x86_64 KVM. Kedua angka adalah rekaman XML, bukan kasus unik yang telah dideduplikasi. Tidak menyatakan performa, TalkBack, arm64 atau seluruh metode telah tervalidasi.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Issue #87 dikomentari dengan bukti exact-SHA dan acceptance yang tersisa: pemetaan seluruh dependensi ke APK/variant, NOTICE lengkap, resolusi GPL-3.0/A.9 dengan approval akuntabel, serta signing produksi dan verifikasi hash. Gap #22/#158/UI #154, ownership negative-PR, physical ARM64, bootstrap 5.000×, dan Completion Audit/DoD lintas-agen tetap terbuka.
- PR #170 (`PLATFORM: record exact-main release evidence`) telah di-merge dengan squash sebagai `16afa60e2430e3506653eaabf29b53128b96b417`; push-main Guard `50252451135` SUCCESS untuk `guard` dan `actionlint`, sedangkan `ownership` di-skip pada push-main. Diff PR #170 hanya empat dokumen PLATFORM. Diff dari code SHA `d97850948e2be2c8e5a991c05f9050efc2c9d7ad` sampai `16afa60…` juga hanya dokumen, sehingga tidak ada bukti uji kode baru yang diklaim.
- Pada 2026-12-18 08:00 UTC, artefak exact-main `statforge-android-candidate` `17206946850` dicoba melalui `gh api .../actions/artifacts/17206946850/zip` dan `gh run download 50251685818 --name statforge-android-candidate`. Keduanya redirect ke `productionresultssa15.blob.core.windows.net` dan berakhir EOF. Artefak terpisah `17206619015` juga gagal melalui `productionresultssa10.blob.core.windows.net`. Sandbox egress allowlist tidak mencakup host Azure Blob tersebut; tidak ada byte artefak, isi APK, hash, atau NOTICE yang diperiksa langsung.
- Run cross-agent `50251893672` dan `50251893853` (workflow head `9460b5cc2f1ca5bfbfac39ba32bd0f4fd662c6bd`) akhirnya SUCCESS; keduanya juga lulus `app-package-audit`. Anotasi run pertama mencatat 8 native smoke records passed pada `hardware-kvm`; run kedua 91 XML case records passed pada `hardware-kvm`. Input `commit_sha` kandidat tidak terekspos oleh API/halaman yang dibaca, sehingga hasil ini dibatasi pada kandidat emulator yang checkout berhasil dan bukan bukti physical ARM64, full UI, varian release exact, atau approval distribusi. Komentar issue #87 `7834272278` mencatat batas akses artefak; issue tetap OPEN.

- P7 rerun code SHA `16afa60e2430e3506653eaabf29b53128b96b417` (main is now `c6d6830`, documentation-only follow-up): Guard `50252451135` passed; oracle `50253012978` passed (17 methods, 24 numerical passes, 180 not implemented); performance `50253012928` passed with 100k×30 at 237.552 ms/101,188 KiB/cancel 5.089 ms, no baseline; native E2E `50253012916` passed the strict required-result verifier but no XML count or acceleration annotation. Separate cross-agent UI run `50251893853` reported 91/0/0/0 on hardware KVM; workflow control SHA `9460b5c`, but dispatch APP SHA not exposed in available metadata, so do not infer it. #87/#22/#158, physical ARM64 and full Completion DoD remain open.

- Exact-main rerun at `627be92`: Guard `50254036953` passed; oracle `50254728694` jobs passed (17 methods, 24 numerical passes, 180 `not_implemented`); performance `50254728640` passed, 100k×30 at 223.065 ms / 101,012 KiB / 5.093 ms cancel, no baseline; native E2E `50254728755` passed strict verifier and `hardware-kvm` annotation, but no XML record count surfaced. No bootstrap 5,000×, physical ARM64, or distribution approval is inferred. #87/#22/#158 and upstream DoD remain open.

- Cross-agent target preflight (PR #173, merged as `cfc57e6`): rebased head `455d20d` passed hosted APP/CORE integration, package audit, Guard, Rust, and actionlint; negative dispatch `50256000829` rejected an all-zero target before checkout and skipped every candidate job. Push-main Guard `50256880104` passed. This is CI fail-closed evidence only; no APP/CORE source change, physical ARM64, distribution approval, bootstrap 5,000×, or global Completion Audit is claimed.

- Cross-agent preflight update on workflow SHA `cfc57e6080d9be1f0a2093083f38d48fd01296c1`: positive dispatches `50257003715`/`50257003745` passed target validation and all APP jobs, including app/package audit. Native smoke emitted 8/0/0/0 XML records with `hardware-kvm`; full UI emitted 92/0/0/0 with `hardware-kvm`. Dispatch APP target SHA is not exposed by run metadata, so no target commit is inferred. Negative zero-SHA run `50256000829` failed only at preflight and skipped candidate jobs, as intended. Latest main Guard `50257251651` passed guard/actionlint; ownership skipped on push-main. None closes ARM64, GPL/distribution, signing, bootstrap or upstream DoD gaps.

- Exact-main P7 at `ae03624`: Guard push `50258624340` success; oracle dispatch `50258818322` success (17 methods, 24 numeric passes, 180 `not_implemented`); performance `50258820085` success, 100k×30 = 236.377 ms / 101,000 KiB / cancel 5.090 ms, no baseline; native E2E `50258818252` success, strict verifier and hardware-KVM annotation, XML count not surfaced. Bootstrap 5,000× unrun; no physical ARM64/distribution claim.

- Cross-agent UI failure on workflow head `28d60e6`: run `50258516545` failed `app-instrumentation` because `WorkspaceUiTest.visibleWorkspaceActionsMeetFortyEightDpTouchTargetAtCompactAndWideWidths` reported Import file at 116×40 dp on a 320 dp screen, below 48 dp. XML summary: 92 passed / 1 failure / 0 error / 0 skipped on x86_64 hardware-KVM. APP issue **#178** is OPEN; dispatch candidate SHA and root cause are not established. APP must reproduce/fix and rerun the exact full suite; no physical ARM64, release approval, or Completion Audit is claimed.

- Cross-agent instrumentation compile failure on workflow head `5d8fe70`: run `50259906325` failed `:app:compileDebugAndroidTestKotlin` with `UNRESOLVED_IMPORT` for `ExperimentalComposeUiHostApi` at candidate `WorkspaceUiTest.kt:20`; no instrumentation cases or device execution were proven. APP issue **#180** is OPEN; dispatch candidate SHA and root cause are not established. APP must inspect the import/opt-in/dependencies and rerun the exact compile and full suite; no physical ARM64, release approval, or Completion Audit is claimed.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 3 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] Provide bootstrap implementation and 5000-replicate performance evidence](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/158)
  - [\[APP→CORE\] Contract and capability for model/project interoperability](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/55)
  - [\[CORE\] Expose tested UniFFI ABI for Android native bridge](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/22)
- for:app: 7 (maksimum 100 issue terbaru diperiksa)
  - [\[APP\] Instrumentation compile fails on ExperimentalComposeUiHostApi import](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/180)
  - [\[APP\] Import file touch target is 40dp high at 320dp width](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/178)
  - [\[APP\] Grid system-missing UI test cannot find row semantics on emulator](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/154)
  - [\[APP\] Back-dismiss script import UI assertion fails on emulator](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/130)
  - [\[APP\] WeightControllerTest fails on candidate adb0ce2](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/106)
  - [\[APP\] Emulator measurement confirmation test missing confirm_measure](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/104)
  - [\[APP\] Emulator instrumentation reports WorkspaceUiTest failures](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/69)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Complete APK third-party notices and distribution licensing review](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/87)

- P7 follow-up after exact-main SHA `37d575d47e4b9f2fa48cc68d4c94b3ba724cb4c0`: oracle run `50261403834` passed (17 methods, 24 numeric passes, 180 `not_implemented`); performance `50261403672` passed at 100k×30, 188.904 ms / 101,124 KiB / cancel 5.082 ms, no baseline; native E2E `50261403632` passed strict verifier with `hardware-kvm`, no XML count. No bootstrap 5,000× or physical ARM64 claim.
- APP follow-up: PR #99 exact head `95a6ac195bdf073629a8dccbde0b611bad098d98` passed Android compile-test (`50261247493`), but that PR run skipped native-engine. Cross-agent workflow run `50261237724` passed APP integration/release-flow/instrumentation/package audit; its instrumentation annotation reports 93 passed / 0 failure / 0 error / 0 skipped on hardware-KVM, but dispatch target SHA is not exposed, so do not attribute those XML records to exact PR #99 head. Issue #180 remains OPEN pending exact-candidate full-suite evidence; #178 accessibility fix/full rerun also remains unconfirmed.
