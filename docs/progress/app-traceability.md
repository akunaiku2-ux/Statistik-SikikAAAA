# Keterlacakan APP — belum selesai

| Persyaratan | Implementasi/bukti | Status |
|---|---|---|
| Master prompt disimpan | `docs/master-prompts/02-AGEN-2-APP-android-ui.md`; SHA-256 di `app.md` | Disimpan dan didorong ke branch APP |
| Antarmuka bridge A.7.2 | `android-app/engine-api/src/main/kotlin/id/statforge/engine/api/EngineGateway.kt` | Dikompilasi dan diuji pada JVM langsung; integrasi bridge Android belum diuji |
| A0 studi desain, versi, ADR | `docs/progress/app.md` | Parsial |
| A1 skeleton, Gradle, parser, tema, navigasi, alur | Delapan modul, tema Expressive awal, UI, fake di source set tes; retry engine | Parsial; hosted `testDebugUnitTest lintDebug assembleDebug` dan audit APK lulus pada `536dd84` (run 49833532833), APK tes dikompilasi; emulator dan perintah Gradle lokal belum sukses |
| A2 Data Studio | `WindowPaging.kt`, `CellMissing.kt`, `ColumnMetadata.kt`, `ImportCopy.kt`, inspector read-only, SAF, undo/redo | Parsial; tipe/label/kode missing dan profil ditampilkan, termasuk paging metadata; operasi edit/transform, bridge nyata, perangkat dan sesi besar belum tervalidasi |
| A3 Analyze & Console | `AnalysisForm.kt`, `SlotColumns.kt`, `RunningAnalysis.kt`, katalog/form, validasi berversi dan konsol | Parsial; picker kompatibel dibatasi 30 kolom dengan pencarian, batas slot dan retry engine diuji JVM; Compose belum diuji perangkat. CORE mengumumkan perintah skrip saat ini read-only, tetapi `script.run.*` masih planned; invalidasi dataset tetap konservatif untuk dukungan masa depan |
| A4 Output Studio | Teks/tabel, formatter, provenance, sitasi, grafik generik, ekspor tabel dan SVG | Parsial; perlindungan output tak didukung dan snapshot ekspor ada; chart interaktif/anotasi, PNG, SAF dan perangkat belum tuntas |
| A5 Model Canvas | `feature-canvas` sketsa lokal, konstruk/jalur, ubah nama, undo/redo dan draf lokal versi awal | Parsial; bukan canvas SEM penuh; build hosted lulus, tetapi belum diuji pada perangkat |
| A6 aksesibilitas, bahasa, mode dan adaptasi | Resource Indonesia/Inggris, label semantik kontrol/sel dan navigasi adaptif awal | Parsial; APK tes berhasil dikompilasi untuk `1d5d341`, audit perangkat, TalkBack dan skala font belum dilakukan |
| A7 semua gerbang B.6, dua putaran completion audit | Belum dijalankan | Belum selesai |

Ini matriks awal, bukan audit penyelesaian; pemetaan lengkap setiap persyaratan dan bukti masih harus dibuat.
