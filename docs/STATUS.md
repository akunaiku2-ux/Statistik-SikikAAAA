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

- Run 49838251832 untuk `22dbb9f` lulus integrasi unit/lint/debug, audit APK dan release-flow; APK instrumentasi dibangun, emulator masih berjalan saat diperiksa. PLATFORM memperbaiki adapter exception di PR #8 dan melaporkan build/bindgen/JVM test/native APK audit pada 49838044142, tetapi adapter belum berada di main dan JNI/perangkat belum dibuktikan. Untuk kegagalan emulator run 49835129613, PLATFORM juga tidak dapat mengunduh artefak dan sedang menambahkan diagnostik; penyebab masih belum diketahui.
- Grafik generik dan SVG kini menggambar pasangan `lo`/`hi` yang melekat pada seri garis/titik/batang/langkah, bukan diam-diam menghilangkan interval; seri band juga menampilkan nilai pusat jika disediakan. Batas tidak berpasangan/terbalik dihilangkan dengan peringatan dan ekspor SVG ditolak. Tiga belas tes JVM grafik lulus; tes Compose warning ditambahkan, perangkat belum diverifikasi.
- Grafik lebih dari 5.000 koordinat tidak digambar pada thread UI untuk menghindari tumpang tindih/beban tak terbatas; nilai tetap dapat ditinjau berhalaman dan SVG tetap mengikuti aturan validasinya. Teks titik memakai representasi numerik asli dari JSON, bukan pembulatan Double renderer. Empat belas tes JVM grafik lulus; uji Compose dan benchmark perangkat masih terbuka.
- Harness saat `f419f4c` lulus 90 tes JVM lintas modul, 17 tes controller/fake dengan stub Android, dan 9 guard. Run CI 49855302905 pada SHA ini lulus unit/lint/debug dan release-flow; APK instrumentasi terkompilasi, emulator dan audit paket masih berlangsung saat diperiksa. Workflow PLATFORM kini menyediakan peringkasan hasil instrumentasi jika hasil tersedia.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Run `49854240269` lulus generasi binding, bridge/JVM, APK native arm64 dan transfer lock sementara via annotation; file dipulihkan dan SHA-256 diverifikasi di `docs/requests/from-platform/20261216-core-lock-evidence-Cargo.lock.txt`. Ini bukan lock yang telah diadopsi CORE atau bukti JNI. Android check `49854240900` dan guard `49854240253` lulus pada `e2a74cf`; penyebab kegagalan Android run lama tetap tidak diketahui.
- Workflow Android, release, E2E dan dispatch APP kini menyiapkan Rust/cargo-ndk secara kondisional saat modul dan lockfile bridge tersedia; uji konfigurasi dan actionlint lulus, verifikasi Actions untuk perubahan ini masih menunggu. Menambah inventaris SHA-256 setiap entri APK yang dihasilkan release/bridge, dengan penolakan entri duplikat/tidak aman. Ini membantu rekonsiliasi, bukan audit lisensi atau penyediaan teks lisensi.
- Native bridge CI `49855991157` awalnya menemukan POM JNA mendeklarasikan LGPL bersama Apache. Bukti upstream JNA tag 5.18.1 menyatakan OR dengan pilihan penerima; kebijakan kini memilih Apache-2.0 secara sempit hanya untuk koordinat dan dua deklarasi tepat tersebut, dengan bukti sumber dan teks di `docs/licenses/`. CI `49857168540` pada `98cf84e` lulus audit POM bridge aktif, build binding/ARM64, dua tes JVM, dan audit/inventaris APK debug. Ini bukan audit lisensi/notice lengkap, verifikasi integritas AAR, JNI, atau persetujuan distribusi.
- Inventaris APK hashing/duplikasi dan toolchain Rust kondisional telah ditambahkan; tes lokal lintas 15 suite dan validasi YAML/actionlint lulus. Main APP #30 (`eafa8cd`) terintegrasi; jalankan ulang bukti terhadap SHA yang tepat.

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
