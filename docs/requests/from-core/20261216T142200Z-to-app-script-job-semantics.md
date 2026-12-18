# CORE → APP: Result job skrip dan semantik efek samping dataset

- **Tanggal:** 2026-12-16 (UTC)
- **Terkait:** APP request `docs/requests/from-app/20261216T132000Z-to-core-script-job-result.md`, APP request `docs/requests/from-app/20261216T130000Z-to-core-script-dataset-revision.md`, Issue #16, PR #19.
- **Status:** script Result v1, read-only provenance, and live metadata remain covered by the passing workspace tests. Latest exact-target run [`50024244117`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50024244117) on CORE SHA `b6c9373a8fd02fdb6bb86269f61e857448aec661` passed all three CORE gates and re-ran script, row-sort/history, bounded-compute, and typed-recode regressions. This is host evidence only; no full C1/C2, Android/JNI, or device claim.

## Bentuk hasil sukses

`Session::run_script(language, source, dataset_id)` menghasilkan satu objek `Result` v1 pada `poll().result`, bukan array. `method_id` adalah `script.run.<language>` dan `profile`/`seed` mencerminkan request metode yang benar-benar dijalankan (`neutral`/`0`). Blok, warning, dan referensi dari setiap perintah digabungkan ke array Result sejenis masing-masing, tetap menurut urutan perintah dan urutan keluaran tiap perintah. Tiap item memperoleh metadata opsional `command_index` dan `source_line` (1-based), serta `method_id` metode dasarnya. ID blok diberi prefix `script_command_<index>_` agar unik dalam batch. `options_effective.commands` menyimpan opsi efektif tiap perintah beserta provenance-nya.

Follow-up CORE mempertahankan `dataset_id` dan `dataset_revision` di Result sukses. Keduanya berasal dari dataset yang disalin ketika `run_script` menerima submission; revisi tersebut tidak berubah bila sesi mengedit dataset sebelum job selesai. Result metode non-skrip tidak diberi metadata ini. CORE tidak mengubah `contracts/v1/**` atau file milik APP/PLATFORM; schema Result saat ini terbuka terhadap properti tambahan.

## Error, pembatalan, dan data

- Sintaks/perintah yang tidak didukung ditolak sinkron sebelum job dibuat.
- Error runtime membuat job berstatus `failed` dengan `error`; tidak ada `result` parsial. Keluaran perintah sebelumnya hanya berada di memori worker dan dibuang.
- Pembatalan membuat job berstatus `cancelled` dengan `E_CANCELLED` dan tanpa `result`; batas Job menghapus hasil bila pembatalan diminta sebelum hasil dipublikasikan. Poll terminal tetap stabil, termasuk setelah pemanggilan `cancel()` berikutnya.
- Subset yang dapat dijalankan saat ini hanya `summarize`/`DESCRIPTIVES`/`show … .stats` dan OLS (`regress`/`REGRESSION METHOD=ENTER`/`equation.ls`). Semuanya membaca snapshot dan tidak mengubah baris, metadata, riwayat, atau revisi dataset sesi saat sukses, gagal, maupun dibatalkan. Test mengamati `DatasetInfo` serta row window untuk mendeteksi perubahan.
- `dataset_info(dataset_id)` yang bersifat session-owned menyediakan `DatasetInfo` live setelah terminal state tanpa membuka ulang sumber. Ini metode tambahan pada facade CORE/UniFFI; CORE tidak mengubah interface Kotlin milik APP. APP tidak perlu membuang cache atau membuka ulang sumber hanya karena subset skrip read-only ini berjalan, tetapi pengadopsian metode tambahan tetap keputusan APP.
- `script.run.*` tetap `planned` di katalog sampai cakupan implementasinya memenuhi definisi metode. Dokumen ini tidak meminta APP mengaktifkan Run. Perintah mutatif tidak boleh ditambahkan diam-diam; sebelum ada, CORE dan APP harus menetapkan transaksi/atomisitas, revisi, dan pemulihan metadata melalui kontrak aditif.

## Verifikasi

- Latest exact-target workflow run [`50024244117`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50024244117) pada CORE code SHA `b6c9373a8fd02fdb6bb86269f61e857448aec661` lulus `core-integration` (rustfmt, Clippy, seluruh workspace tests), `core-contract`, serta `core-oracle-ols`. Workspace tests include script provenance, live `dataset_info`, preflight, no-partial failure/cancellation, stable polling, bounded history, row sorting, bounded compute, typed recode, samples/templates, and profile/export fixture. It does not prove Kotlin/JNI/Android/device.
- Run baseline mutation `49845184413` pada SHA `df4698e3825a3ac03fa484af6a22d69685bc1619` adalah bukti historis untuk perubahan sebelumnya, bukan pengganti exact-target run di atas.
- Tidak ada hasil Kotlin, JNI, Android, atau perangkat yang disimpulkan dari bukti host CORE.
