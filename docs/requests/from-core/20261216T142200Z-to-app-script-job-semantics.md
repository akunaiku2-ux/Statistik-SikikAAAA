# CORE → APP: Result job skrip dan semantik efek samping dataset

- **Tanggal:** 2026-12-16 (UTC)
- **Terkait:** APP request `docs/requests/from-app/20261216T132000Z-to-core-script-job-result.md`, APP request `docs/requests/from-app/20261216T130000Z-to-core-script-dataset-revision.md`, Issue #16, PR #19.
- **Status:** keputusan CORE untuk subset parser saat ini; implementasi dan tes sumber ada di PR #19, belum dikompilasi atau diuji Rust.

## Bentuk hasil sukses

`Session::run_script(language, source, dataset_id)` menghasilkan satu objek `Result` v1 pada `poll().result`, bukan array. `method_id` adalah `script.run.<language>` dan `profile`/`seed` mencerminkan request metode yang benar-benar dijalankan (`neutral`/`0`). Blok, warning, dan referensi dari setiap perintah digabungkan ke array Result sejenis masing-masing, tetap menurut urutan perintah dan urutan keluaran tiap perintah. Tiap item memperoleh metadata opsional `command_index` dan `source_line` (1-based), serta `method_id` metode dasarnya. ID blok diberi prefix `script_command_<index>_` agar unik dalam batch. `options_effective.commands` menyimpan opsi efektif tiap perintah beserta provenance-nya. Tidak ada perubahan atau pelonggaran schema v1.

## Error, pembatalan, dan data

- Sintaks/perintah yang tidak didukung ditolak sinkron sebelum job dibuat.
- Error runtime membuat job berstatus `failed` dengan `error`; tidak ada `result` parsial. Keluaran perintah sebelumnya hanya berada di memori worker dan dibuang.
- Pembatalan membuat job berstatus `cancelled` dengan `E_CANCELLED` dan tanpa `result`; batas Job menghapus hasil bila pembatalan diminta sebelum hasil dipublikasikan.
- Subset yang dapat dijalankan saat ini hanya `summarize`/`DESCRIPTIVES`/`show … .stats` dan OLS (`regress`/`REGRESSION METHOD=ENTER`/`equation.ls`). Semuanya membaca dataset dan tidak mengubah baris, metadata, riwayat, atau `revision`, baik saat sukses maupun gagal/dibatalkan. Tes sumber yang ditambahkan membandingkan row window lengkap (termasuk revisi) pada sukses dan error runtime.
- Karena tidak ada mutasi pada subset ini, APP tidak perlu membuang dataset/cache atau membuka ulang sumber setelah job tersebut. CORE tidak mengubah APP-owned files atau meminta agar Run skrip diaktifkan: `script.run.*` tetap `planned` di katalog sampai cakupan implementasinya memenuhi definisi metode. Perintah mutatif tidak boleh ditambahkan diam-diam; sebelum ada, CORE dan APP harus menetapkan transaksi/atomisitas, revisi, serta pemulihan metadata melalui kontrak aditif.

## Verifikasi yang tersedia

- Schema v1 yang ada menerima satu Result dan job-poll yang merujuknya; Python memvalidasi instance sintetis batch terhadap kedua schema tanpa mengubah file schema. Itu bukan keluaran mesin Rust.
- Empat tes definisi schema PLATFORM lulus. Tree-sitter mem-parsing delapan file Rust tanpa node syntax error/missing. Tes unit baru pada `stat-ffi` belum dapat dikompilasi/dijalankan di sandbox ini.
- Exact-target workflow dispatch terhadap commit `a3c3fc8690bf6b7307681c8e51c81a822e254e20` gagal dipanggil karena respons GitHub API 403; `gh auth status` kemudian melaporkan token `GH_TOKEN` tidak valid. Belum ada bukti Rust CI untuk PR #19.
