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

- Ekspor tabel/SVG yang callback picker-nya kembali setelah hasil berganti kini memberi pesan yang jelas alih-alih diam-diam tidak menulis; ekspor saat operasi lain berjalan juga memberi pesan untuk memilih ulang. File kosong dapat tertinggal karena dokumen sudah dibuat oleh SAF. Tes controller pesan lulus dengan stub; tes Compose dan alur picker perangkat belum diuji.
- CI run 49832964899 (`404bf2c`) dan 49833532833 (`536dd84`) lulus integrasi unit/lint/debug, audit paket dan release-flow; APK instrumentasi dibangun, software emulator masih berjalan pada pemeriksaan ini. Run 49832780260 lulus integrasi/audit/release-flow tetapi build instrumentasinya gagal resolusi plugin Kotlin; ini tidak membuktikan tes perangkat. Harness terbaru lulus 84 tes JVM lintas modul, 16 tes controller/fake dengan stub Android dan 9 guard, sebelum tambahan tes pesan stale.
- Distribusi inspector di atas 500 bin tidak digambar menjadi bar yang saling menutupi; pesan menjelaskan alternatif teks berhalaman yang mempertahankan semua nilai asli. Tes JVM batas ini lulus, tes Compose ditambahkan; ini pengaman, bukan bukti target frame rate.
- Inspector memperingatkan jika sebagian statistik kolom dari engine berbentuk kompleks/tidak dikenal, sambil tetap menampilkan statistik skalar yang tersedia; tes parser lulus. Tes Compose warning belum dijalankan perangkat.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Bridge CI `49837152588` pada `a3c11d1` lulus generasi Kotlin UniFFI, build ARM64/ELF 16 KiB, kompilasi adapter dan app serta task JVM dengan lockfile sementara. Nama error hasil generator sebenarnya `BridgeException.Json`; penerusan JSON dan konversi bilangan diuji di JVM, bukan JNI/perangkat. Penguatan berikutnya memastikan tes benar-benar berjalan dan mengaudit seluruh ELF/ZIP/signature APK yang memuat bridge; belum ada klaim rilis/lisensi. APP #26 masuk main `3d55b14` dan diintegrasikan.
- CI `49838044142` pada `32981d1` lulus kompilasi bridge/app, memverifikasi dua tes JVM konversi dan penerusan JSON benar-benar berjalan, serta audit ABI, semua ELF 16 KiB, ZIP alignment dan signature APK debug dengan bridge aktif memakai lockfile sementara. Ini bukan JNI/perangkat atau audit lisensi distribusi. Issue adapter #29 ditutup; #22 tetap terbuka.
- Menambah diagnostik instrumentation untuk menandai skrip emulator dimulai dan merangkum XML uji yang tersedia; run lama `49835129613` tidak dapat didiagnosis lebih jauh karena annotation generik dan host log/artifak EOF. Tidak mengklaim tes telah berjalan.
- Run `49854240269` lulus generasi binding, bridge/JVM, APK native arm64 dan transfer lock sementara via annotation; file dipulihkan dan SHA-256 diverifikasi di `docs/requests/from-platform/20261216-core-lock-evidence-Cargo.lock.txt`. Ini bukan lock yang telah diadopsi CORE atau bukti JNI. Android check `49854240900` dan guard `49854240253` lulus pada `e2a74cf`; penyebab kegagalan Android run lama tetap tidak diketahui.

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
