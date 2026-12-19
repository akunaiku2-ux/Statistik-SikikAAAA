# JOURNAL CORE

Hanya ditambah di akhir. Satu entri per unit kerja, berisi tindakan, keputusan, dan bukti yang benar-benar terlihat.

## 2026-12-19 — Rebaseline charter v2.0.0 dan direktif cakupan A.8

**Konteks sesi.** Workspace adalah clone dangkal (`.git/shallow` = `f1b7ccd`) dari `origin/main` `f1b7ccd4330f163b4640fc7e655e29b3013e73af` pada branch platform `arena/ac62285e-statistik-sikikaaaa`. Prompt Agen-1 yang dilampirkan pemilik memakai **CHARTER v2.0.0** (532 baris, 30 judul `# BAGIAN`/`## A.x`/`## B.x`, berakhir dengan `<!-- END-OF-MASTER-PROMPT CORE -->`), sedangkan salinan yang ada di repo (`docs/progress/core-master-prompt.md`, 356 baris) masih **v1.0.0** (21 judul). Sesuai A.0 butir 6 dan instruksi pemilik butir 4, versi pesan berlaku.

**Tindakan.**
1. Prompt v2.0.0 disimpan utuh ke `docs/agents/core/MASTER_PROMPT.md` (jalur kepemilikan A.4 v2) dengan `cp`, bukan ditulis ulang dari ingatan. Verifikasi: `cmp` terhadap berkas lampiran mengembalikan status 0; 30 judul sama banyak; baris penanda akhir ada; SHA-256 `68a5a1fcda8eb5afadef32503fbaa2c57e06404a964bb74758f01a811e61f931`.
2. `LEDGER.md`, `JOURNAL.md`, dan `TRACEABILITY.md` dibuat di `docs/progress/core/` sesuai A.0 butir 4 dan A.4 v2.
3. LEDGER v1 dimigrasikan: semua tugas C-001…C-054 tetap ada, tidak ada riwayat tugas yang dihapus.

**Audit lingkungan (C-001).** `cargo`, `rustc`, dan `rustfmt` tidak tersedia (`cargo: command not found`); `python3` 3.11.2 dan `node` ada. `gh auth status` menunjukkan login sebagai `akunaiku2-ux` dengan `GH_TOKEN` dan operasi git lewat HTTPS; izin push/PR/Issue dapat dipakai. `.github/workflows` memuat 13 workflow; tujuh di antaranya menerima `workflow_dispatch` (`ci-bridge`, `ci-cross-agent`, `ci-e2e`, `ci-nist`, `ci-nist-polynomial`, `ci-oracle`, `ci-performance`). Karena itu seluruh kompilasi dan tes Rust diverifikasi lewat GitHub Actions, bukan sandbox (A.3.3).

**Audit keadaan repo (bukti dari berkas, bukan ingatan).**
- `rust-core` berisi lima crate sesuai B.4 dengan total ±13 ribu baris Rust; `stat-ffi/src/lib.rs` mengekspos seluruh entry point A.7.1 beserta `Session`/`Job` dan adapter UniFFI `=0.33.0`.
- `stat-engine/src/registry.rs` memuat 121 ID P1 A.8; hanya `general.descriptives.summary`, `general.descriptives.explore`, dan `general.reg.ols` berstatus `implemented`.
- Operasi `dataset_apply` untuk `compute`, `recode`, `filter`, `split`, `weight`, `set_measure`, `set_value_labels`, `set_user_missing`, `edit_cell`, `rename`, `drop_column`, `sort`, dan `make_dummies` semuanya ada; `impute*` belum.
- `stat-linalg` baru memuat QR/Householder, least squares, dan pengaman rank; Cholesky, SVD, dan eigen belum ada.
- Format berkas yang didukung: CSV/TSV (tulis tangan). Parquet, XLSX, SAV/ZSAV, dan DTA belum ada. `.splsm` (subset struktural), `.sforge` (JSON-only ZIP32), dan `request.model` (validasi saja) sudah ada.
- `docs/progress/core.md` (178 baris), `docs/progress/core-traceability.md` (97 baris), dan `docs/progress/core-master-prompt.md` (v1) adalah artefak jalur lama; ketiganya tetap disimpan sebagai riwayat dan diberi penunjuk ke jalur kanonik baru.

**Keputusan 1 — cakupan.** Direktif pemilik 2026-12-19 mengalihkan seluruh penulisan kode metode A.8 (283 ID) ke agen A.8 terpisah. CORE tetap mengerjakan seluruh mandat lain. Dicatat sebagai ADR `CORE-0018`; tugas yang sepenuhnya bergantung pada kode metode ditandai `BLOCKED_EXTERNAL` dengan bukti delegasi, dan tugas campuran dipecah menjadi sub-tugas.

**Keputusan 2 — nama branch.** A.0/A.5 menetapkan prefiks `agent-core/`, tetapi platform menetapkan branch sesi `arena/ac62285e-statistik-sikikaaaa` dan melarang pembuatan/pemindahan branch. Branch platform dipakai; penyimpangan dicatat di `docs/blockers/core.md`. Commit tetap memakai identitas `StatForge CORE Agent` dan trailer `Agent: core`.

**Keputusan 3 — jalur memori.** Jalur kanonik memori CORE adalah `docs/agents/core/MASTER_PROMPT.md` dan `docs/progress/core/{LEDGER,JOURNAL,TRACEABILITY}.md` (A.4 v2). Artefak jalur v1 tidak dihapus.

**Temuan gerbang CI (kepemilikan).** Branch `arena/*` tidak membawa prefiks agen, sehingga `scripts/check_ownership.py` mewajibkan **tepat satu** label `for:core`/`for:app`/`for:platform` pada PR dan membaca label itu dari payload event. PR tanpa label gagal di job `ownership` sebelum isi diff dinilai; menambahkan label saja tidak memicu ulang karena `ci-guard` hanya berjalan pada `opened`/`synchronize`/`reopened`. Karena itu setiap PR dari sesi ini memasang label `for:core` saat dibuat, dan pemeriksaan ulang dilakukan dengan push commit baru, bukan `gh run rerun` (yang memakai payload event lama).

**Bukti.** `cmp` master prompt = 0; `git status` bersih sebelum penulisan; `git diff --check` dijalankan sebelum commit; tidak ada `cargo` lokal sehingga klaim kompilasi tidak dibuat di entri ini.
