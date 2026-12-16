# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

- Commit CORE awal `e4e00f9`, `0df90ca`, `0c7cf7b`, `d782824` berada di riwayat branch aktif. PR #1 dan PR #5 sudah merged; PR PLATFORM #8 masih terbuka pada branch terpisah.
- PR #27 is OPEN from this active branch; Guard/ownership/actionlint run `49831330917` succeeded. Exact-target run `49831871853` tested CORE SHA `35a65971dcb0a08122dd50dcdc7f4c0e3b968206` and passed core integration, contract, and OLS oracle. PR #23 merged at `baaacbe8`
- Lanjutkan C1 setelah merekam exact-target pass: request lockfile/dependency-license/cargo-deny evidence dan Kotlin/Android build/JNI/16 KB verification masih menunggu PLATFORM; lanjutkan A.7.1 functionality yang belum tersedia. Jangan menyatakan fase selesai sebelum acceptance gates tersebut dan entrypoint yang tersisa dibuktikan.
- Setelah C1 benar-benar lolos, lanjutkan C2–C7 berurutan, perbarui traceability dan blocker per unit, serta jangan mengubah area milik APP/PLATFORM.

## APP

[Progres lengkap](progress/app.md)

- Tombol batal job kini tersedia sejak operasi analisis/skrip dimulai, termasuk sebelum progress pertama; permintaan batal yang datang sebelum runner terpasang diteruskan ke runner yang tepat. Tes pembatalan segera dan 12 tes controller/fake lain lulus dengan stub Android. Native cancellation dan tampilan pada perangkat tetap memerlukan pengujian.
- Pembatalan juga ditandai secara sinkron saat runner sedang memanggil validasi engine; tes dengan latch memastikan job belum dimulai setelah batal sebelum validasi kembali. 19 tes controller/runner lulus dengan stub Android. Pengujian UI tombol sebelum progress ditambahkan tetapi belum dijalankan pada perangkat.
- Output tabel kini membedakan nilai non-skalar/tidak terwakili dari null, memperingatkan kolom/baris berbentuk tidak dikenal atau tidak persegi, dan menonaktifkan ekspor untuk bentuk yang tidak lengkap (juga divalidasi kembali di controller). Lima tes JVM bentuk/format lulus; tes Compose peringatan belum diuji perangkat.
- Hasil CI: run 49827767973 (`e06093a`) dan 49828148957 (`cd27e64`) lulus integrasi unit/lint/assemble, audit paket, dan release-flow debug-signed; instrumentasi masing-masing masih menunggu emulator pada pemeriksaan terakhir. Harness langsung terbaru lulus 79 tes JVM lintas modul, 19 tes controller/format dengan stub Android, dan 9 guard. Run 49829308835 menargetkan `8282bb5`; jangan menyamakan hasil SHA berbeda.

## PLATFORM

[Progres lengkap](progress/platform.md)

- CI oracle `49830201227` pada `7f2f26c` lulus pembanding R, empat kasus batas summary dan empat kasus batas OLS melalui job engine langsung, guard cakupan serta snapshot status; ini bukan cakupan JNI atau seluruh edge-case. Guard `49830200914`, Rust `49830201142`, kontrak `49830201088` dan Android `49830201051` juga lulus pada tree tersebut. Main maju ke `c33ec1f` (APP #25) dan digabung tanpa konflik; bukti Android pada head APP terdahulu tidak otomatis membuktikan SHA terakhir.
- Exact APP main `c33ec1fa339423b694a7f5edfcf77747134cbec8` lulus unit/lint/debug, audit ABI/ELF 16 KiB/zipalign/signature dan release-flow debug-signed pada dispatch `49831175068`; instrumen/emulator tidak dijalankan dan tidak ada klaim bridge atau rilis produksi. Hasil dibagikan pada issue #12.
- CORE #27 bergabung main `f000e09` dengan facade UniFFI 0.33.0; lockfile reproducible masih belum tersedia. Menambahkan CI prasyarat bridge untuk menghasilkan lockfile sementara sebagai artefak, menghasilkan Kotlin dari metadata cdylib dan membangun serta menguji ELF Android arm64 16 KiB; hasil CI baru belum diketahui dan ini bukan tes JNI, gateway, APK, atau lisensi distribusi.
- CI bridge `49833110957` berhasil membangun `.so` Android arm64 dan memverifikasi alignment ELF 16 KiB menggunakan lockfile sementara; pembangkitan Kotlin gagal karena CLI dipanggil di luar workspace dan memakai format konfigurasi lama. Workflow diperbaiki agar membaca metadata dari workspace dan config per-crate; hasil perbaikan belum diketahui. Belum ada APK/JNI/emulator.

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
