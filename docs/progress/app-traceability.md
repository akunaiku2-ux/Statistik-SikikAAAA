# Keterlacakan APP — belum selesai

| Persyaratan | Implementasi/bukti | Status |
|---|---|---|
| Master prompt disimpan | `docs/master-prompts/02-AGEN-2-APP-android-ui.md`; SHA-256 di `app.md` | Disimpan dan didorong ke branch APP |
| Antarmuka bridge A.7.2 | `android-app/engine-api/src/main/kotlin/id/statforge/engine/api/EngineGateway.kt` | Dikompilasi dan diuji JVM; smoke JNI independen x86_64 pada SHA `14302ee` berhasil (50111728765), cakupan terbatas sampel dan ringkasan; perangkat fisik/arm64 belum diuji |
| A0 studi desain, versi, ADR | `docs/progress/app.md` | Parsial |
| A1 skeleton, Gradle, parser, tema, navigasi, alur | Delapan modul, tema Expressive awal, UI, fake di source set tes; retry engine | Parsial; hosted `testDebugUnitTest lintDebug assembleDebug`, audit APK dan release-flow lulus pada `2b632ad` (run 49947222315), APK tes dikompilasi; emulator dengan gateway palsu berhasil (50111799556, SHA `df090cc`); perintah Gradle lokal belum sukses |
| A2 Data Studio | `WindowPaging.kt`, `CellMissing.kt`, `CellEdit.kt`, `ColumnRename.kt`, inspector, SAF bersnapshot dan undo/redo | Parsial; tingkat pengukuran, nama, sel bertipe, penghapusan kolom, sort satu kolom, penambahan label dan kode missing terhubung ke kontrak CORE dengan konfirmasi; edit/hapus label dan kode lama tersedia untuk definisi yang didukung; operasi lain dan sesi besar belum tervalidasi; smoke JNI sampel/ringkasan x86_64 lulus, bukan validasi menyeluruh Data Studio |
| A3 Analyze & Console | `AnalysisForm.kt`, `SampleTemplate.kt`, `SlotColumns.kt`, `RunningAnalysis.kt`, katalog/form, validasi berversi dan konsol | Parsial; template sample CORE v1 divalidasi terhadap katalog dan dataset lalu diisi untuk ditinjau (tanpa auto-run), picker kompatibel dalam `ModalBottomSheet` dibatasi 30 kolom per halaman, pilihan yang tersaring tetap dapat ditinjau/dilepas; batas slot dan retry engine diuji JVM; draf pilihan variabel lokal dengan pemulihan terkonfirmasi lulus unit/lint/debug CI pada `ee56940`, tetapi pengujian pemulihan proses/perangkat fisik masih menunggu; suite Compose gateway palsu lulus pada emulator x86_64 (50111799556). CORE mengumumkan perintah skrip saat ini read-only, tetapi `script.run.*` masih planned; invalidasi dataset tetap konservatif untuk dukungan masa depan |
| A4 Output Studio | Teks/tabel, formatter, provenance, sitasi, grafik generik, ekspor tabel dan SVG | Parsial; perlindungan output tak didukung dan snapshot ekspor ada; navigasi titik dan inspeksi teks tersedia; ekspor PNG terbatas ditambahkan; anotasi dan validasi SAF/perangkat belum tuntas |
| A5 Model Canvas | `feature-canvas` sketsa lokal, konstruk/jalur, posisi seret/tombol, tata otomatis, undo/redo dan draf lokal versi 2 dengan migrasi v1 | Parsial; bukan canvas SEM penuh; build hosted lulus, tetapi suite Compose gateway palsu lulus pada emulator x86_64 (50111799556); belum diuji pada perangkat fisik |
| A6 aksesibilitas, bahasa, mode dan adaptasi | Resource Indonesia/Inggris, label semantik kontrol/sel dan navigasi adaptif awal | Parsial; APK tes berhasil dikompilasi untuk `1d5d341`, suite emulator `df090cc` mencakup satu alur inspector dengan Compose fontScale 2, bukan audit sistem/semua layar; TalkBack dan perangkat fisik belum diuji |
| A7 semua gerbang B.6, dua putaran completion audit | Belum dijalankan | Belum selesai |

Ini matriks awal, bukan audit penyelesaian; pemetaan lengkap setiap persyaratan dan bukti masih harus dibuat.

Bukti instrumentasi run 49943958106 pada `f004816`: APK tes terkompilasi, tetapi KVM tidak tersedia dan emulator timeout sebelum skrip dimulai; tidak ada kasus tes yang dijalankan. Run 49947222315 untuk `2b632ad` masih berada di tahap emulator pada pemeriksaan terakhir. Pemeriksaan lokal 118 tes langsung menggunakan JVM dan stub Android, bukan Gradle atau perangkat.

PR #40 (`3552489`, merge `773fdb0`) menambah sort satu kolom; verifikasi lokal langsung 14 tes controller/parser memakai runner ringan dan stub Android, bukan Gradle/device. CI Android exact-head belum didispatch karena rate limit GitHub.

Pada kode `76ff3fb`, 135 tes lintas modul/controller lulus melalui `kotlinc` dan `org.junit.runner.JUnitCore`, dengan runtime serialisasi dari sumber dan stub Android. Ini tidak menggantikan perintah Gradle lokal atau pengujian perangkat. PR #42 masih memerlukan Android CI exact-head.

## Bukti emulator terbaru (bukan completion audit)

- Exact merge head `0f5d5d1` lulus UI emulator x86_64 dengan KVM (50157832257: 69 rekaman XML, nol gagal/error/skipped), Android unit/lint/debug + audit runtime (50157848442), native prerequisites (50157848485) dan kompilasi APK tes (50157848469). UI mencakup gateway palsu, dataset sintetis besar, satu kasus locale Indonesia/font Compose 2×, ActivityScenario.recreate dan dispatcher predictive-back. Ini bukan pengukuran FPS/memori, audit TalkBack, uji semua bahasa/ukuran, atau proses mati.
- Independent JNI smoke exact merge head `0f5d5d1` lulus pada x86_64 KVM (50157837180, satu rekaman sample/summary). Uji perangkat fisik arm64 dan interoperabilitas yang lebih luas tetap terbuka.

- UI gateway palsu: run 50111799556 pada `df090cc` lulus dengan 62 rekaman XML, nol gagal/error/skipped. Rekaman tidak dideduplikasi. Ini mencakup alur Review inspector dengan `LocalDensity` fontScale 2, bukan audit font sistem, semua workspace atau TalkBack.
- Smoke bridge independen: run 50111728765 pada `14302ee` lulus satu kasus `NativeEngineSmokeTest.realBridgeLoadsSampleAndRunsSummary` pada emulator x86_64 menggunakan bridge nyata. Bukan bukti seluruh metode, arm64, UI end-to-end, perangkat fisik, atau rilis.
- Cakupan analisis dan provenance split: `DatasetScope.kt`, `SplitGroup.kt`, `StatForgeScreen.kt`, `DataModels.kt`, dan guard ekspor menampilkan filter/bobot/grup aktif, kunci grup pada hasil/peringatan, dan menolak ekspor yang membuang identitas grup. Run 50200828694 pada `301f689` lulus 71 rekaman XML x86_64 KVM dengan gateway palsu dan CI unit/lint/debug; smoke JNI terpisah 50201648681 hanya mencakup sample/summary. Belum ada kontrol konfigurasi split/bobot atau E2E split dengan engine nyata; bukan audit penyelesaian.
