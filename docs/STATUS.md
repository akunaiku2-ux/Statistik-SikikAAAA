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

- Deretan aksi/paginasi yang tidak menggunakan bobot layout sekarang dapat digulir horizontal ketika label atau font besar tidak muat; kontrol lompat baris tetap memakai layout berbobot. Ini mitigasi layout, bukan bukti audit ukuran layar/font atau TalkBack.
- Retry setelah `LinkageError` saat sesi sudah aktif sekarang membuang metadata/data/hasil sesi lama, menutup sesi lama secara defensif dan membersihkan cache sebelum membuka sesi baru; tidak menampilkan dataset lama seolah masih terhubung. Delapan belas tes controller/fake lulus pada harness stub Android termasuk regresi ini; belum membuktikan lifecycle JNI/perangkat.
- Parser menolak metadata dataset yang tidak konsisten (ID kosong, jumlah/indeks/nama kolom tidak valid atau duplikat, angka negatif). Jika Undo/Redo gagal atau responsnya tidak dapat dibaca setelah panggilan engine, APP secara konservatif membuang metadata/hasil yang mungkin usang dan meminta dataset dibuka ulang; tidak menganggap mutasi pasti gagal. Tes kontrak dan 19 tes controller/fake lulus dengan harness JVM/stub; integrasi native belum terbukti.
- Pengguna dapat membuka daftar sample kembali meskipun dataset sudah aktif; memilih sample lain meminta konfirmasi bahwa form analisis dan output saat ini dibersihkan. Sampel awal tetap satu ketukan; ini tidak mengklaim data CORE tertanam tersedia. Tes Compose alur konfirmasi ditambahkan, belum dijalankan di perangkat.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Diagnostik E2E dispatch `49942571642` (`fdd41de`): lock sementara dibuat, readiness lulus, APK native dan APK instrumentasi dikompilasi dengan target ARM64/x86_64, dan tes verifier hasil lulus; gate KVM gagal sehingga emulator/test JNI tidak dijalankan. Run PR `49942579112` gagal mengunduh plugin Gradle Kotlin 2.5.0 (penyebab kegagalan resolusi belum diketahui); tes perangkat tidak tersangkut pada hasil tersebut. Trigger verifier diperluas agar perubahan skrip/tes memicu workflow, dan hash lock diagnostik diekspos sebagai annotation.
- PR E2E `49943407986` pada `7ff1795` lulus kompilasi test dan unit verifier (tanpa lock CORE, bukan eksekusi native); Android `49943408065`, bridge `49943408151`, cross-agent `49943408126`, guard `49943407983`, Rust, kontrak, oracle dan performance lulus pada SHA tersebut. Kegagalan resolusi plugin run sebelumnya tidak berulang; penyebabnya tetap tidak diketahui.
- Smoke perangkat saat ini juga bergantung pada sample `sample.survey_likert_pls`, yang pada exact main `eafa8cd` masih mengembalikan `E_METHOD_NOT_IMPLEMENTED`; CORE diberitahu di #22. Pemeriksa baru mensyaratkan satu engine x86_64 nonkosong dalam APK emulator sebelum KVM, dengan tiga tes QA lokal total lulus. Kehadiran file tidak membuktikan pemuatan JNI.
- Diagnostik E2E `49944305274` pada `becc535` lulus kompilasi APK native/test dan pemeriksaan engine x86_64 nonkosong; SHA-256 lock sementara `edf918e39fb9ac4752afd318001f887fbed2b6cc549d444b54db160132d3a6dd`. Gate KVM gagal sebelum emulator dijalankan, maka JNI/test dan sample tidak terbukti. PR compile `49944314657`, Android `49944314651`, native bridge `49944314625`, cross-agent `49944314553`, guard `49944314902`, Rust, kontrak, oracle, NIST, performa, dan validasi release lulus pada `becc535`. Main APP #31 (`6117eda`) telah digabung; CI perlu berjalan lagi terhadap tree gabungan.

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
