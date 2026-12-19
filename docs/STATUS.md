# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

SHA sumber yang diberikan pemanggil: `16aa486f4e78c7ff0229bb0fc8cb4c8c8c184ce5`; verifikasi asal input dan konteks run CI.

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

- PR #217 branch was rebased onto main; merge status became MERGEABLE/CLEAN. Added required `for:platform` role label after first Guard ownership failure caused by a missing label. On the subsequent synchronize check head `41f2041`, actionlint, Guard ownership and guard, Rust, compile-test, CORE contract/integration and target preflight passed; some APP PR-event and native-engine jobs skipped by event design; APP integration was pending at last rollup. Do not call all PR checks terminal until remaining check reaches a conclusion.
- GitHub issue #87 is now closed (closed event by repository owner at 2026-12-18T14:12:52Z). Record the state as closed, but do not infer from that alone that a production APK has been signed, distributed, or physically inspected. Remaining tracked cross-agent issues include #22, #158, #191 and #197; APP #209 remains open.
B.2 workflows/caching/paths remain in `.github/workflows/**` and `docs/ci/README.md`; current PR actionlint and guard passes validate syntax/invariants, but this does not prove every future release event. B.3 maps to `.github/ownership.yml`, `scripts/check_ownership.py`, and `qa/guard`; the previous owner-label failure was corrected operationally, then ownership passed on the subsequent labeled head; no intentional violating GitHub PR or external protected-ruleset evidence is added. B.4 maps to engine-bridge/readiness/ELF/E2E; exact-main x86_64 bridge E2E succeeded, while issue #22 and physical ARM64 acceptance remain. B.5 maps to R generator, harness, and probe; current coverage count is 36 numerical / 180 not implemented, not full registry/profile coverage. B.6 maps to schemas, E2E, performance, license/release gates; current smoke and runtime checks pass, but 5,000 bootstrap remains unmeasured and issue #87 closure is not itself signed-artifact evidence. B.7 docs/status are refreshed below; cross-agent snapshots still don't establish peer DoD. B.8/B.9 fallbacks/P7 monitoring continue. B.10.3/4/5/6/7 are not wholly met.
Rechecked exact current-main run SHA for Oracle, performance, and E2E; confirmed exact-target APP native smoke versus selected SAF UI failure and full-suite timeouts are separate run modes. Oracle regression reporters were skipped, performance had no baseline and no bootstrap trial, E2E has no XML count and is not physical ARM64. Rechecked PR #217 checks by exact head; the role label is present and ownership passed, but APP integration was still pending. Closed #87 is not upgraded into independent APK/legal/signing verification. Peer issues #22/#158/#191/#197 and APP #209 remain open; no CORE/APP source changed. Therefore both review passes confirm the global Definition of Done is NOT met; this is an interim audit, not a final completion certificate.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 6 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] AGEN-1 master-prompt reconciliation — GitHub evidence 2026-12-18](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/197)
  - [\[AMEND\] Document additive dataset_info UniFFI surface](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/191)
  - [\[CORE\] Define engine_info git_sha provenance for exact builds](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/190)
  - [\[CORE\] Provide bootstrap implementation and 5000-replicate performance evidence](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/158)
  - [\[APP→CORE\] Contract and capability for model/project interoperability](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/55)
  - [\[CORE\] Expose tested UniFFI ABI for Android native bridge](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/22)
- for:app: 2 (maksimum 100 issue terbaru diperiksa)
  - [\[APP\] Exact-head instrumentation run times out before reporting results](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/209)
  - [\[AMEND\] Document additive dataset_info UniFFI surface](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/191)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[AMEND\] Document additive dataset_info UniFFI surface](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/191)
