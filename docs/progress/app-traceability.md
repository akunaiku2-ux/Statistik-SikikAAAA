# Keterlacakan APP — belum selesai

| Persyaratan | Implementasi/bukti | Status |
|---|---|---|
| Master prompt disimpan | `docs/master-prompts/02-AGEN-2-APP-android-ui.md`; SHA-256 di `app.md` | Disimpan dan didorong ke branch APP |
| Antarmuka bridge A.7.2 | `android-app/engine-api/src/main/kotlin/id/statforge/engine/api/EngineGateway.kt` | Dikompilasi dan diuji pada JVM langsung; integrasi bridge Android belum diuji |
| A0 studi desain, versi, ADR | `docs/progress/app.md` | Parsial |
| A1 skeleton, Gradle, parser, tema, navigasi, alur | `android-app/`; delapan modul, tema Expressive awal, UI, fake di tes | Parsial; job hosted `testDebugUnitTest lintDebug assembleDebug` lulus untuk SHA `b69f870` (run 49813859440); APK tes Compose dikompilasi pada SHA `1d5d341` (run 49813073203), tetapi tes emulator dan perintah Gradle lokal belum sukses |
| A2 Data Studio | `WindowPaging.kt`, `CellMissing.kt`, `ImportCopy.kt`: jendela 50 baris/10 kolom, nilai hilang, inspector read-only, SAF, undo/redo awal | Parsial; tes JVM dan Gradle hosted lulus pada `b69f870`; operasi edit/transform, impor aktual lewat bridge, perangkat dan sesi besar belum tervalidasi |
| A3 Analyze & Console | `AnalysisForm.kt`, `RunningAnalysis.kt`, `OptionInput.kt`, layar katalog/form, validasi otomatis berversi, opsi dan konsol skrip awal | Parsial; Gradle hosted lulus pada `b69f870`, tetapi tes perangkat belum berhasil; kontrak side-effect skrip belum jelas |
| A4 Output Studio | Teks/tabel, formatter, sitasi, grafik generik, ekspor tabel dan SVG awal | Parsial; Gradle hosted lulus pada `b69f870`; chart menolak bentuk yang tidak didukung, anotasi belum dirender, SAF/perangkat belum diuji, PNG belum ada |
| A5 Model Canvas | `feature-canvas` sketsa lokal, konstruk/jalur, ubah nama, undo/redo dan draf lokal versi awal | Parsial; bukan canvas SEM penuh; build hosted lulus, tetapi belum diuji pada perangkat |
| A6 aksesibilitas, bahasa, mode dan adaptasi | Resource Indonesia/Inggris, label semantik kontrol/sel dan navigasi adaptif awal | Parsial; APK tes berhasil dikompilasi untuk `1d5d341`, audit perangkat, TalkBack dan skala font belum dilakukan |
| A7 semua gerbang B.6, dua putaran completion audit | Belum dijalankan | Belum selesai |

Ini matriks awal, bukan audit penyelesaian; pemetaan lengkap setiap persyaratan dan bukti masih harus dibuat.
