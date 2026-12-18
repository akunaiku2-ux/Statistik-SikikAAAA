# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

- PR #27 merged pada `f000e09`; Guard/ownership/actionlint run `49832144917` succeeded. Older milestones: bridge baseline SHA `35a65971dcb0a08122dd50dcdc7f4c0e3b968206` lulus `49831871853`, CSV/TSV SHA `3ff4fc1cbdb834242cde7f6d2a3f3c3c8a984b9d` lulus `49836399563`, bounded-history/lockfile SHA `c97f98286dbe80bbda3f48ef5adbb3250b4868a3` lulus `49861867454`, dan sample/template tests lulus `49943588652`. Earlier exact-target CORE validation, including the subsequent row-sort implementation, ran as `49989028329` on SHA `b133c1b412d46e3d3d04957ac9f5dd543c141ee7`.
- Bounded safe `compute` includes raw-order one-stored-row `lag(expr)` and first-difference `diff(expr)`. `lag` passed PR Rust/workspace run `50121476956` at code SHA `250f281d8309d1fe770f501e866bab50a7489127`; `diff` (current minus immediately previous stored-row value, first row/missing operands missing, without filter/Split Group compaction) passed exact-head Rust run [`50135541856`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50135541856) at code SHA `a1f33ef4606db08d25eb15ca91933fb8ca48ad7b` and companion `compile-test` [`50135541827`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50135541827). Rust formatting, Clippy, workspace tests, NIST, metadata/license, and the recorded PR checks passed; `native-engine` and report jobs were skipped, so JNI/device runtime is not established. PR #58 remains open.
- PLATFORM PR #8 tetap OPEN. Rust run `49838993558` dan native run `49838993693` membuktikan dependency/native gates pada PLATFORM PR tree, bukan exact current CORE source. Lockfile handoff diverifikasi dan diadopsi di `rust-core/Cargo.lock`. At tested PR code head `250f281d8309d1fe770f501e866bab50a7489127`, Rust metadata/license steps, Android build/audit, and native prerequisites passed in run `50121476956`; JNI/device runtime and distribution approval remain unproven. Older Android check `49838994841` failed generically without diagnosis. Issue #22 tetap OPEN; Issue #28 CORE sample/template implementation and tests passed on earlier host run `49945190719` and were rerun in the broader current workspace validation `49989028329`, but APP DTO integration is not claimed. Issue #29 ditutup.
- Lanjutkan pekerjaan CORE tanpa menunggu PLATFORM: pertahankan C1 terbuka dan teruskan acceptance secara urut. Empat sample A.7.7 kini tertanam; profile/export v1 shapes memiliki fixture/test; lockfile checked-in. At tested code head `a1f33ef4606db08d25eb15ca91933fb8ca48ad7b`, the `diff` Rust/workspace run `50135541856`, companion `compile-test` `50135541827`, and listed PR checks passed; `native-engine` and report jobs were skipped. Source-license review, JNI/device runtime, distribution approval, and remaining A.7.1 surfaces still need evidence or explicit blockers. Jangan klaim C1/C2/DoD penuh; jangan mengubah area APP/PLATFORM.
- Setelah C1 benar-benar lolos, lanjutkan C2–C7 berurutan, perbarui traceability dan blocker per unit, serta jangan mengubah area milik APP/PLATFORM.

## APP

[Progres lengkap](progress/app.md)

- Kompilasi Kotlin 2.5.0 langsung dengan serialisasi 1.13.0 dari sumber, stub Android dan runner asersi ringan: **18 tes** parser/nama/paging/controller/mutasi lulus (termasuk kode missing dan respons tidak cocok). Ini bukan JUnit/Gradle resmi atau tes perangkat. Tree-sitter mem-parsing file produksi dan UI test yang berubah; resource Inggris/Indonesia cocok. Compose cancellation test ditambahkan, belum dijalankan. PR #41 dokumentasi digabung sebagai `fef2290`.
- Inspector kini juga dapat menambah satu label nilai dengan teks kode persis sebagaimana dimasukkan; peta label yang ada dipertahankan, kode duplikat dan input tidak valid/terlalu besar ditolak. Tidak menebak bagaimana engine menghubungkan kode dengan nilai. Konfirmasi menyatakan dampak metadata/form/output; snapshot dan peta respons diverifikasi, edit/hapus label lama belum tersedia.
- Setelah penambahan label, kompilasi langsung Kotlin dengan runtime serialisasi aktual dan stub Android menjalankan **21 tes** controller/paging/parser dengan runner asersi ringan: seluruhnya lulus. Lima file Kotlin yang berubah ter-parse dan 164 resource APP serta 55 resource Data Studio cocok lintas bahasa. Compose, JNI dan Gradle lokal tetap belum terbukti; dispatch sebelumnya untuk PR #42 terhalang HTTP 403 rate limit API.
- Verifikasi tambahan pada kode `76ff3fb`: runtime serialisasi 1.13.0 dan JUnit 4.13.2 dikompilasi dari sumber resmi di direktori sementara; kompilasi Kotlin langsung dengan stub Android dan `org.junit.runner.JUnitCore` menjalankan **135 tes**, semuanya lulus. Ini termasuk controller, parser dan pengujian lintas modul yang dependensinya tersedia, bukan `testDebugUnitTest` Gradle, Compose/instrumentasi atau JNI. Percobaan awal membangun runtime serialisasi membutuhkan opt-in internal dan manifest versi; setelah diperbaiki, kompilasi dan perintah JUnit di atas berhasil. PR #42 masih menunggu Android CI; dispatch `76ff3fb` kembali ditolak HTTP 403 rate limit, dan PLATFORM diminta membantu melalui issue #12.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Menambahkan mode akselerasi aktual (`hardware-kvm` atau `software`) sebagai output terstruktur dan anotasi/ringkasan pada kedua workflow emulator; input opt-in tidak lagi disamakan dengan mode yang benar-benar digunakan. Mode tidak diketahui fail-closed dan tetap perlu XML lulus. 7 tes emulator dan 16 tes workflow lokal lulus; bukti CI menunggu.
- PR #94 merge `09be9b10a9c996e78de157574fdd91e5d46d21ad`: mode emulator aktual kini dicatat terstruktur. Dispatch JNI `50151939284` lulus dengan mode aktual `hardware-kvm` walau fallback diizinkan; UI APP `439b7366bff49b8da4caafdb9bafc50e77bb505d` `50151923599` juga hardware-kvm dan 69 passed / 0 failure/error/skipped XML records. Tidak membuktikan stabilitas atau penyebab kegagalan historis #69; head berubah.
- Dedicated main push JNI `50153257079` pada `09be9b10a9c996e78de157574fdd91e5d46d21ad` lulus verifier smoke dengan anotasi mode `hardware-kvm`; issue #12 ditutup karena permintaan akses CI/dispatch dan build debug exact APP terpenuhi. Tidak menutup UI #69 atau lisensi/signing #87.
- Suite Python QA lokal: 239 tes pada 19 direktori `qa/*` lulus dengan PyYAML/jsonschema/license-expression di environment sementara. Ini tes unit/sintetis pendukung, bukan substitusi pengujian engine nyata, Android atau audit distribusi.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 3 (maksimum 100 issue terbaru diperiksa)
  - [\[CORE\] NIST polynomial OLS facade exceeds certified-value tolerance](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/59)
  - [\[APP→CORE\] Contract and capability for model/project interoperability](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/55)
  - [\[CORE\] Expose tested UniFFI ABI for Android native bridge](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/22)
- for:app: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[APP\] Emulator instrumentation reports WorkspaceUiTest failures](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/69)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Complete APK third-party notices and distribution licensing review](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/87)
