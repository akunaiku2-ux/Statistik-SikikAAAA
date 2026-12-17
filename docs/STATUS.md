# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

- PR #27 merged pada `f000e09`; Guard/ownership/actionlint run `49832144917` succeeded. Older milestones: bridge baseline SHA `35a65971dcb0a08122dd50dcdc7f4c0e3b968206` lulus `49831871853`, CSV/TSV SHA `3ff4fc1cbdb834242cde7f6d2a3f3c3c8a984b9d` lulus `49836399563`, bounded-history/lockfile SHA `c97f98286dbe80bbda3f48ef5adbb3250b4868a3` lulus `49861867454`, dan sample/template tests lulus `49943588652`. Latest exact-target CORE validation, including the subsequent row-sort implementation, is run `49989028329` on SHA `b133c1b412d46e3d3d04957ac9f5dd543c141ee7`.
- PLATFORM PR #8 tetap OPEN. Rust run `49838993558` dan native run `49838993693` membuktikan dependency/native gates pada PLATFORM PR tree, bukan exact current CORE source. Lockfile handoff diverifikasi dan diadopsi di `rust-core/Cargo.lock`; exact-current cargo metadata/SPDX/cargo-deny, native ARM64/16 KB/Kotlin/APK, dan JNI/device masih terbuka. Android check `49838994841` gagal generik tanpa diagnosis. Issue #22 tetap OPEN; Issue #28 CORE sample/template implementation and tests passed on earlier host run `49945190719` and were rerun in the broader current workspace validation `49989028329`, but APP DTO integration is not claimed. Issue #29 ditutup.
- Lanjutkan pekerjaan CORE tanpa menunggu PLATFORM: pertahankan C1 terbuka dan teruskan acceptance secara urut. Empat sample A.7.7 kini tertanam; profile/export v1 shapes memiliki fixture/test; lockfile checked-in. Exact-target Cargo metadata/SPDX/cargo-deny, Kotlin/native ARM64 `.so` + ELF 16 KB, JNI/device evidence, Android check yang belum terdiagnosis, dan API A.7.1 lain yang masih kurang harus diselesaikan atau diblokir dengan bukti. Jangan klaim C1/C2/DoD penuh; jangan mengubah area APP/PLATFORM.
- Setelah C1 benar-benar lolos, lanjutkan C2–C7 berurutan, perbarui traceability dan blocker per unit, serta jangan mengubah area milik APP/PLATFORM.

## APP

[Progres lengkap](progress/app.md)

- CORE PR #39 (`8028302`) menyediakan `sort` satu kolom, stabil untuk nilai sama dan menempatkan missing di akhir. Inspector APP kini menawarkan menaik/menurun dengan konfirmasi bahwa seluruh baris bergerak bersama, form/output dihapus, dan undo bergantung riwayat engine. Snapshot serta respons diverifikasi; pengurutan dinonaktifkan saat filter aktif. Hasil urutan berasal dari engine, bukan perhitungan APP. Tes controller dan Compose ditambahkan, belum dijalankan pada unit ini.
- CI 49991248778 untuk `f815076` dilaporkan lulus unit/lint/debug, release-flow dan audit APK pada pemeriksaan terakhir; perakitan/eksekusi instrumentasi belum terkonfirmasi. PR #38 digabung sebagai `eafac78`. API GitHub mencapai rate limit sementara setelah pemantauan CI; hasil instrumentasi terakhir tidak dapat diperiksa dan tidak boleh dianggap lulus.
- PR #40 digabung sebagai `773fdb0`. Pengujian langsung `kotlinc -jvm-target 17` pada `3552489` dengan runtime serialisasi 1.13.0 yang dikompilasi dari sumber, stub Android dan runner asersi JUnit ringan: **14 tes controller/paging/mutasi, parser edit sel dan nama kolom lulus**, termasuk sort stale/filter. Ini bukan runner JUnit/Gradle resmi, Compose, JNI atau perangkat. Tree-sitter mem-parsing file produksi yang berubah; dua file tes besar juga menimbulkan galat parser pada `origin/main` yang sudah lolos CI, sehingga tidak dipakai sebagai bukti gagal/lulus tes tersebut.
- Percobaan ulang perintah wajib `JAVA_HOME=/tmp/app-toolchain/java/package/jre ./gradlew testDebugUnitTest assembleDebug` di `android-app` gagal sebelum Gradle dimulai: `SSLHandshakeException` / `EOFException` ketika mengambil distribusi 9.6.0. Toolchain sementara dari npm hanya untuk eksplorasi dan tidak dikirim. Dispatch CI untuk `3552489` ditolak HTTP 403 rate limit GitHub; unit/lint/build Android pada commit sort belum terbukti, meskipun guard/ownership/actionlint PR lulus.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Generator `THIRD_PARTY_LICENSES.DRAFT.md` disiapkan: memasukkan ringkasan POM, bukti Cargo dan sumber upstream, memverifikasi hash/ukuran serta menandai secara jelas INCOMPLETE; draft bukan persetujuan distribusi atau pemetaan lengkap APK. Kandidat native akan melampirkannya setelah audit; 11 tes gate/evidence/draft, 15 tes release dan enam tes workflow lulus lokal. Bukti CI terhadap data dependency nyata masih diperlukan.
- CI bridge `49992721573` pada `d059bf5` lulus seluruh job termasuk pembuatan draft dari dependency nyata, metadata Cargo, POM, dan perbandingan native: APK debug memuat tiga library ARM64; graphics-path cocok dengan kandidat AAR `androidx.graphics:graphics-path:1.1.0`, JNA cocok `net.java.dev.jna:jna:5.18.1`, dan engine cocok build Rust. Pengumpul menemukan 55 komponen metadata Cargo, enam tanpa berkas dan tujuh perlu ditinjau. Ini bukti terbatas pada run/APK debug, bukan pemilihan varian release atau kepatuhan distribusi. Job Android license terpisah di run yang sama gagal resolusi plugin Kotlin Gradle; penyebab belum terbukti.
- CI oracle kini menjalankan seluruh 26 tes unit comparator/coverage/boundary, bukan hanya tes comparator summary; semuanya lulus lokal. Tes draft bertambah untuk symlink keluar, data biner dan sumber oversized: 14 tes gate/evidence/draft lulus lokal. Pengujian CLI nyata setelah perubahan baru masih diperlukan.
- Run PR `49993338651` pada `e24ae72` lulus bridge native, Rust, guard/actionlint, oracle, Android dan audit POM; compile E2E gagal saat memaketkan `feature-canvas:packageDebugAndroidTest`, penyebab mendasarnya belum diketahui dan ulangan masih berjalan saat dicatat. Workflow smoke kini memilih task `:app:` secara eksplisit untuk build dan instrumentasi tes yang berada di app; ini tidak menyatakan tes modul lain lulus, tidak menghapus pemeriksaan APK x86_64 atau keharusan XML test perangkat. Tes scope lokal, YAML dan actionlint lulus; CI commit baru masih diperlukan.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 2 (maksimum 100 issue terbaru diperiksa)
  - [\[APP→CORE\] Optional sample quick-template role mappings](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/28)
  - [\[CORE\] Expose tested UniFFI ABI for Android native bridge](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/22)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Jalankan Android CI pada branch APP dan sediakan workflow dispatch](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/12)
