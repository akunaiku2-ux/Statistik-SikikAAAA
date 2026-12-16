# Keterlacakan APP — belum selesai

| Persyaratan | Implementasi/bukti | Status |
|---|---|---|
| Master prompt disimpan | `docs/master-prompts/02-AGEN-2-APP-android-ui.md`; SHA-256 di `app.md` | Disimpan dan didorong ke branch APP |
| Antarmuka bridge A.7.2 | `android-app/engine-api/src/main/kotlin/id/statforge/engine/api/EngineGateway.kt` | Dikompilasi dan diuji pada JVM langsung; integrasi bridge Android belum diuji |
| A0 studi desain, versi, ADR | `docs/progress/app.md` | Parsial |
| A1 skeleton, Gradle, parser, tema, navigasi, alur | `android-app/`; delapan modul, tema Expressive awal, UI, fake di tes | Parsial; tes/lint/assemble Gradle standalone lulus pada SHA 289c0f9; source tes Compose baru belum dikompilasi/dijalankan, integrasi dan perubahan berikutnya belum tervalidasi |
| A2 Data Studio | `WindowPaging.kt`, jendela 50 baris/10 kolom, inspector read-only, sample, SAF, undo/redo awal | Parsial; tes Gradle standalone lulus pada SHA 4433107, belum diuji pada perangkat |
| A3 Analyze & Console | `AnalysisForm.kt`, `RunningAnalysis.kt`, `OptionInput.kt`, layar katalog/form, validasi otomatis berversi, opsi dan konsol skrip awal | Parsial; tes Gradle standalone lulus pada SHA 4433107, belum diuji pada perangkat |
| A4 Output Studio | Teks/tabel, formatter, sitasi, grafik generik, ekspor tabel dan SVG awal | Parsial; Gradle standalone lulus pada SHA 4433107, SAF/perangkat belum diuji, PNG dan banyak fitur lain belum ada |
| A5 Model Canvas | `feature-canvas` sketsa lokal, konstruk/jalur, undo/redo dan draf lokal versi awal | Parsial; bukan canvas SEM penuh, belum diuji Android |
| A6 aksesibilitas, bahasa, mode dan adaptasi | Resource Indonesia/Inggris, tema dan navigasi adaptif awal | Parsial; audit perangkat, TalkBack dan skala font belum dilakukan |
| A7 semua gerbang B.6, dua putaran completion audit | Belum dijalankan | Belum selesai |

Ini matriks awal, bukan audit penyelesaian; pemetaan lengkap setiap persyaratan dan bukti masih harus dibuat.
