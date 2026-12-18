# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

SHA sumber yang diberikan pemanggil: `25ed08fe5bfa541f3c6483c604551f4d00939252`; verifikasi asal input dan konteks run CI.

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

- Dispatch CORE `50228528365` gagal rustfmt pada `stat-data/src/lib.rs` di kandidat yang diuji (anotasi job `154912770032`); SHA target belum dapat dipastikan dari metadata yang tersedia dan tidak disamakan dengan SHA workflow. Job kontrak dan oracle run itu lulus. Jangan mengatribusikan hasil ini ke main atau kandidat tertentu tanpa bukti.
- **P7 exact-main verification after PR #138**: exact `bd39add9199f9c6b2d0274f4062d62686ff4f437` is main (PR #138). Guard `50230947134` passed actionlint and guard; ownership skipped on main as expected. Oracle dispatch `50231330615` passed both `summary-engine` and native R fixture regeneration on this exact SHA. The harness reported coverage for all implemented catalog IDs, but the downloadable logs/artifact could not be retrieved (Azure artifact/log endpoints returned EOF), so do not infer fixture-level pass totals from this run summary. Performance dispatch `50231330613` passed: one candidate 100,000×30 smoke measured 170.438 ms, 100,996 KiB peak RSS, cancel 5.085 ms; no baseline was supplied, regression comparison not run; bootstrap readiness remains reported, not completed. Native Android E2E dispatch `50231330754` passed on this exact SHA: APK/test APK compiled, x86_64 engine verified, emulator acceleration selected and native smoke test plus required-pass verifier succeeded. This is one x86_64 emulator smoke, not ARM64 device proof, all API coverage, or distribution approval. The hosted logs/artifacts API returned EOF when requesting downloadable logs, so retain the job-level conclusions only. Main exact `bd39add` thus improves evidence over `5a5c15c` but does not close ownership negative PR, all-method oracle breadth, bootstrap 5,000×, release/licensing, or upstream DoD.
- **Post-PR #141 cross-agent completion:** run `50231676285` completed successfully on candidate/main source SHA `bd39add9199f9c6b2d0274f4062d62686ff4f437`; `app-release-flow` passed and the overall run passed. CORE jobs were skipped; `app-integration` and `app-instrumentation` job conclusions should be read individually before treating them as evidence (the run listing alone previously showed them in progress). The source SHA predates the docs-only PR #141 merge `25ed08fe5bfa541f3c6483c604551f4d00939252`; no code changed in that merge. This is not app DoD or release approval.
- `docs/ci/README.md` and the `engine-bridge` README are maintained as human-facing descriptions. The bridge README was corrected to match actual conditional behavior: native source set is activated only when both CORE Cargo.toml and Cargo.lock exist; absent inputs mean fallback without gateway, not a working native bridge.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 2 (maksimum 100 issue terbaru diperiksa)
  - [\[APP→CORE\] Contract and capability for model/project interoperability](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/55)
  - [\[CORE\] Expose tested UniFFI ABI for Android native bridge](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/22)
- for:app: 5 (maksimum 100 issue terbaru diperiksa)
  - [\[APP\] Back-dismiss script import UI assertion fails on emulator](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/130)
  - [\[APP\] Recode type confirmation UI test cannot find cancel control](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/127)
  - [\[APP\] WeightControllerTest fails on candidate adb0ce2](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/106)
  - [\[APP\] Emulator measurement confirmation test missing confirm_measure](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/104)
  - [\[APP\] Emulator instrumentation reports WorkspaceUiTest failures](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/69)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Complete APK third-party notices and distribution licensing review](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/87)
