# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

- PR #27 merged pada `f000e09`; Guard/ownership/actionlint run `49832144917` succeeded. Bridge baseline SHA `35a65971dcb0a08122dd50dcdc7f4c0e3b968206` lulus `49831871853`, CSV/TSV SHA `3ff4fc1cbdb834242cde7f6d2a3f3c3c8a984b9d` lulus `49836399563`, dan bounded-history/lockfile SHA `c97f98286dbe80bbda3f48ef5adbb3250b4868a3` lulus `49861867454`. Sample catalog/loading/templates lulus pada `49943588652`; profile/export fixture tests dan full CORE host validation terbaru lulus exact-target run `49945190719` pada SHA `397f9bfb052d7c9ab7f4c247b74365e199d5f16c`.
- PLATFORM PR #8 tetap OPEN. Rust run `49838993558` dan native run `49838993693` membuktikan dependency/native gates pada PLATFORM PR tree, bukan exact current CORE source. Lockfile handoff diverifikasi dan diadopsi di `rust-core/Cargo.lock`; exact-current cargo metadata/SPDX/cargo-deny, native ARM64/16 KB/Kotlin/APK, dan JNI/device masih terbuka. Android check `49838994841` gagal generik tanpa diagnosis. Issue #22 tetap OPEN; Issue #28 CORE sample/template implementation dan tests lulus di host run `49945190719`, tetapi APP tidak mengubah DTO/consumption; request/PR reference tetap dilacak terpisah. Issue #29 ditutup.
- Lanjutkan pekerjaan CORE tanpa menunggu PLATFORM: pertahankan C1 terbuka dan teruskan acceptance secara urut. Empat sample A.7.7 kini tertanam; profile/export v1 shapes memiliki fixture/test; lockfile checked-in. Exact-target Cargo metadata/SPDX/cargo-deny, Kotlin/native ARM64 `.so` + ELF 16 KB, JNI/device evidence, Android check yang belum terdiagnosis, dan API A.7.1 lain yang masih kurang harus diselesaikan atau diblokir dengan bukti. Jangan klaim C1/C2/DoD penuh; jangan mengubah area APP/PLATFORM.
- Setelah C1 benar-benar lolos, lanjutkan C2–C7 berurutan, perbarui traceability dan blocker per unit, serta jangan mengubah area milik APP/PLATFORM.

## APP

[Progres lengkap](progress/app.md)

- CORE mendokumentasikan operasi `set_measure` v1. APP menambahkan pengubahan tingkat pengukuran di inspector dengan konfirmasi yang menjelaskan bahwa nilai data tidak dikonversi dan form/output akan dibersihkan. Callback terikat dataset/revisi; respons mutasi harus kembali dengan ID yang sama, revisi lebih baru, dan tingkat yang diminta, atau state dataset dibuang secara konservatif. Undo memakai metadata dari engine; implementasi tidak mengklaim semua operasi Data Studio selesai. Tes controller dan Compose ditambahkan; pada titik commit ini belum dijalankan, CI Android diperlukan.
- Run 49947222315 instrumentasi gagal sebelum skrip tes: KVM tidak tersedia, emulator timeout saat boot, nol kasus. Unit/lint/debug, audit dan release-flow pada SHA `2b632ad` berhasil; bukan bukti perangkat atau JNI. PR #34 digabung sebagai `79ea40d`.
- CORE v1 `rename` juga dihubungkan ke inspector: nama diverifikasi unik, tidak kosong, UTF-8 valid, tanpa spasi tepi dan dibatasi panjang; pengguna meninjau konfirmasi dampak pada form/output. Snapshot dataset/revisi diperiksa sebelum mutasi, respons harus menunjukkan ID yang sama, revisi lebih baru dan nama baru pada indeks yang tepat; hasil tak pasti menginvalidasi state. Tes unit nama, controller, dan Compose pembatalan ditambahkan; belum dijalankan saat catatan ini. Perubahan UI hanya menawarkan operasi yang didokumentasikan CORE, bukan seluruh operasi transformasi.
- CI [49989080822](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49989080822) pada `bd15dd9` lulus unit/lint/debug, release-flow, audit APK dan perakitan APK instrumentasi; emulator masih berjalan pada pemeriksaan. PR #35 digabung sebagai `fd03a76`; perangkat/JNI tetap belum terbukti.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Bridge `49991976090` pada `cc6ae77` lulus. Selain Rust dan JNA yang cocok byte, APK debug `libandroidx.graphics.path.so` cocok byte dengan kandidat cache `androidx.graphics:graphics-path:1.1.0` dari graf POM release; varian debug dan atribusi lengkap tetap belum terbukti. Tes lokal gabungan 15 suite menghasilkan 124 tes lulus, YAML dan actionlint lulus.
- Generator `THIRD_PARTY_LICENSES.DRAFT.md` disiapkan: memasukkan ringkasan POM, bukti Cargo dan sumber upstream, memverifikasi hash/ukuran serta menandai secara jelas INCOMPLETE; draft bukan persetujuan distribusi atau pemetaan lengkap APK. Kandidat native akan melampirkannya setelah audit; 11 tes gate/evidence/draft, 15 tes release dan enam tes workflow lulus lokal. Bukti CI terhadap data dependency nyata masih diperlukan.
- CI bridge `49992721573` pada `d059bf5` lulus seluruh job termasuk pembuatan draft dari dependency nyata, metadata Cargo, POM, dan perbandingan native: APK debug memuat tiga library ARM64; graphics-path cocok dengan kandidat AAR `androidx.graphics:graphics-path:1.1.0`, JNA cocok `net.java.dev.jna:jna:5.18.1`, dan engine cocok build Rust. Pengumpul menemukan 55 komponen metadata Cargo, enam tanpa berkas dan tujuh perlu ditinjau. Ini bukti terbatas pada run/APK debug, bukan pemilihan varian release atau kepatuhan distribusi. Job Android license terpisah di run yang sama gagal resolusi plugin Kotlin Gradle; penyebab belum terbukti.
- CI oracle kini menjalankan seluruh 26 tes unit comparator/coverage/boundary, bukan hanya tes comparator summary; semuanya lulus lokal. Tes draft bertambah untuk symlink keluar, data biner dan sumber oversized: 14 tes gate/evidence/draft lulus lokal. Pengujian CLI nyata setelah perubahan baru masih diperlukan.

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
