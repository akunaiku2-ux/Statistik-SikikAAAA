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

## 2026-12-19 — C-007.2 guard A.7.5 selesai (banyak isu + `fix` yang dapat diterapkan)

**Masalah.** `validate_request` mengembalikan bentuk A.7.5 tetapi berhenti pada masalah struktural pertama dan selalu menuliskan `fix: null`. Klien hanya dapat menemukan satu masalah per percobaan dan harus menebak perbaikannya. Guard juga tidak melihat data: kolom konstan, kolom dengan nilai hilang, atau kolom yang seluruhnya hilang baru gagal di estimator.

**Perubahan (`rust-core/stat-ffi/src/lib.rs`).** `validate_roles` diganti `collect_role_issues` yang mengumpulkan isu dari setiap slot peran, kolom, dan opsi dalam urutan deterministik (slot tak dikenal, lalu urutan slot deskriptor, lalu kunci opsi). Tipe baru `ValidationIssue`, `IssueSeverity`, dan `FixAction` membangun JSON A.7.5 melalui satu jalur (`validation_response`). `ok` hanya melihat isu bersevel `error`. Perbaikan yang ditawarkan hanya yang dapat diputuskan dari data tersimpan: `make_dummies`, `change_measure`, `drop_zero_variance_column`, `drop_missing_rows` (dengan `missing_count`). Diagnostik kolom (`collect_column_diagnostics`) menghitung sel *system-missing* dan *user-missing*; kolom yang seluruhnya hilang menjadi `error` tanpa `fix`. Diagnostik data hanya berjalan bila tidak ada isu struktural, agar tidak menenggelamkan perbaikan yang penting. Metode `planned` tetap `E_METHOD_NOT_IMPLEMENTED` (wilayah agen A.8). Keputusan dan batas klaim ada di ADR `CORE-0019`.

**Tes.** Lima tes baru: tiga isu struktural sekaligus, peringatan varians-nol dan nilai hilang yang menjaga `ok:true` (termasuk `missing_count`), galat semua-hilang tanpa `fix`, `change_measure` untuk kolom numerik ber-measure nominal, dan *user-missing* yang dihitung hilang. Satu asersi lama yang menuntut `fix: null` untuk kolom teks di slot numerik diperbarui menjadi pemeriksaan `make_dummies`; tidak ada cakupan yang dihapus.

**Bukti hosted.** Target immutable `736f0d37c8aa1eaec2ac9b5c0e478797493e5cbe`. Run Rust [`50445966081`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50445966081): `Check formatting`, `Run clippy` (`-D warnings`), `Test workspace`, perbandingan linear algebra NIST, dan `cargo-deny` semuanya `success`. Run contract/schema [`50445966017`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50445966017) (`schema`, `script-contract`), quick oracle subset [`50445966030`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50445966030), Android [`50445966080`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50445966080), serta compile-test [`50445966033`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50445966033) lulus; `native-engine` di-skip. Ini bukti host, bukan JNI/perangkat.

**Catatan operasional (keterbatasan lingkungan).** Log job Actions tidak dapat diunduh dari sandbox (`results-receiver.actions.githubusercontent.com` tidak terjangkau). Dua kanal terbukti cukup: `actions/runs/<id>/jobs` memberi status per langkah, dan `check-runs/<id>/annotations` memberi potongan keluaran yang dipancarkan `summarize_rustfmt.py`. Karena itu kegagalan `rustfmt` dapat diperbaiki presisi, sedangkan kegagalan `clippy`/`test` hanya terlihat sebagai langkah yang gagal tanpa teks. Kompensasinya: kode disusun konservatif dan setiap perubahan diverifikasi pada SHA immutable, bukan pada kepala PR yang bergerak.

**Status.** C-007.2 `DONE`. Berikutnya dalam urutan non-metode: C-003 (`stat-linalg`: Cholesky, SVD, eigen, deteksi rank) karena menjadi fondasi C-004/C-005 dan seluruh estimator.

## 2026-12-19 — C-003.1 Cholesky selesai; loopumpan balik CI diperluas

**Perubahan (`rust-core/stat-linalg/src/lib.rs`).** `Matrix::cholesky_decompose` (+ `_cancellable`) dan `CholeskyDecomposition::solve` menyelesaikan `A x = b` dengan substitusi maju/mundur pada `L` dan `Lᵀ`, tanpa membentuk invers. Simetri dituntut sampai toleransi `64·ε·n·max|A|` karena pembulatan Gram `XᵀX` menyisakan selisih di bit terakhir; definit-positif diperiksa per pivot dan melaporkan indeks pivot gagal. Varian galat baru aditif: `NotSquare`, `NotSymmetric`, `NotPositiveDefinite`. Tanpa pivoting, dengan target terdokumentasi matriks Gram berkondisi baik. C-003 dipecah menjadi C-003.1…C-003.4 agar tiap dekomposisi selesai serial.

**Kegagalan dan perbaikan (jujur).** Percobaan pertama (`d87bdeb`) gagal hanya di Clippy: `neg_cmp_op_on_partial_ord` pada `!(sum > 0.0)` (galat NaN perlu ditangani eksplisit) dan dua `needless_range_loop` pada indeks `rhs`/`solution` di tes. Perbaikan `dd3dbf6`: pivot dibandingkan langsung (`sum <= 0.0 || sum.is_nan()`) dan irisan solusi diiterasi lewat `enumerate`. Tidak ada toleransi yang dilonggarkan dan tidak ada tes yang dihapus.

**Loopumpan balik CI (koreksi catatan sebelumnya).** Anotasi `check-runs/<id>/annotations` ternyata memuat keluaran `scripts/summarize_rust_check.py` **dan** `summarize_rustfmt.py`; keduanya mencetak `::error::`. Jadi kegagalan `clippy` dan `test` juga terbaca, bukan hanya `rustfmt`. Yang tetap tidak tersedia hanya log mentah. Praktiknya: `actions/runs/<id>/jobs` untuk status per langkah, `check-runs/<id>/annotations` untuk isi diagnostik.

**Bukti hosted.** Target immutable `dd3dbf6061240a6a2518583cf56ace554bec25ec`. Rust run [`50447163735`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50447163735): `Check formatting`, `Run clippy` (`-D warnings`), `Test workspace`, dan `Compare linear algebra to NIST datasets` semuanya `success`. Contract/schema run [`50447163725`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50447163725) lulus. Sebelas check non-skipped hijau pada kepala PR.

## 2026-12-19 — Batas tugas: sinkronisasi `main` dan antrean baru

`origin/main` bergerak selama sesi: PR #227 (dokumen charter) dan #228 (guard A.7.5) di-squash ke `8b30b8f`, lalu PR #99 milik jalur APP masuk sebagai merge commit `f5f6d96`. Rebase biasa mencoba memutar ulang commit guard yang sudah di-squash sehingga bentrok di `stat-ffi/src/lib.rs`; penyelesaiannya `git reset --hard origin/main` lalu `cherry-pick` hanya tiga commit yang benar-benar baru (Cholesky dan dokumennya), tanpa menulis ulang riwayat `main` dan tanpa menyentuh jalur APP/PLATFORM.

Pada batas tugas ini dipindai Issue terbuka berlabel `for:core` dan `docs/requests/from-*/`. Hasil pemetaan ke LEDGER: #190 (provenance `git_sha`) → C-055, #22 (bukti ABI untuk PLATFORM) → C-056, #158 (bootstrap 5.000 replikasi) → C-057 `BLOCKED_EXTERNAL` karena bergantung pada kode metode A.8. #197, #191, dan #55 tidak menambah tugas baru di luar yang sudah tercatat.

## 2026-12-19 — C-003.2 eigen simetris selesai; format trailer commit di gate baru

**Perubahan (`rust-core/stat-linalg/src/lib.rs`).** `Matrix::eigen_symmetric` (+ `_cancellable`) dan `EigenDecomposition { values, vectors }`: Jacobi siklik, nilai eigen menurun, vektor eigen sebagai kolom, matriks kerja disimetrikan eksak setelah pemeriksaan toleransi sadar-skala, rotasi berhenti pada resolusi entri terbesar, dan `NotConverged` bila 64 sapuan tidak cukup. Pembatalan diperiksa antar-rotasi. Tes: 2x2 eksak, urutan menurun pada matriks diagonal, residu + identitas trace pada Gram 3x3, penolakan input tidak layak, serta `proptest` benih `20261220` (64 kasus simetris acak; toleransi `1e-10·(1+‖A‖F)`).

**Temuan gerbang baru PLATFORM (`repository-quality`).** Workflow `ci-guard.yml` kini memuat job `repository-quality` yang menjalankan `scripts/check_repo_quality.py`, `editorconfig-checker`, `typos`, dan lint Markdown. Tiga aturan yang menyentuh CORE secara langsung: (1) hanya pesan commit **HEAD** yang diperiksa, dan trailer harus persis `Agent: CORE`/`Agent: APP`/`Agent: PLATFORM` — huruf besar; (2) penanda `TODO:`/`TODO(` di berkas yang berubah wajib menyebut nomor Issue pada baris yang sama; (3) emoji ditolak. Charter A.0/A.5 menulis trailer huruf kecil (`core`), sehingga gate menolak bentuk yang charter minta. Sesi ini memakai bentuk huruf besar agar gate hijau, dan perbedaan itu dilaporkan ke PLATFORM lewat Issue agar charter dan gate diselaraskan, bukan diputuskan sepihak oleh CORE. Aturan (2) juga menjelaskan bahwa status `TODO` di LEDGER aman selama tidak diikuti `:` atau `(`.

**Bukti hosted.** Target immutable `9f26f12a61dc13676acbd110ee84522e5260de81`: Rust run [`50449435693`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50449435693) (format, Clippy, workspace tests, NIST, cargo-deny) dan `repository-quality` run [`50449435740`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50449435740) lulus; dua belas check non-skipped hijau.

## 2026-12-19 — C-003.3 SVD selesai; bentuk galat CI yang benar-benar terjadi

**Perubahan (`rust-core/stat-linalg/src/lib.rs`).** `Matrix::svd` (+ `_cancellable`) dan `SvdDecomposition { singular_values, left_vectors, right_vectors }` dengan SVD tipis: `k = min(m, n)` kolom, nilai singular menurun, kedua faktor ortonormal per kolom. Algoritme Jacobi satu sisi (Hestenes) dipilih karena ortogonalitas faktor terjaga secara konstruksi dan nilai singular kecil diperoleh dengan akurasi relatif tinggi; Gram `AᵀA` akan mengkuadratkan kondisi matriks, dan iterasi pangkat kehilangan ortogonalitas pada nilai singular berkelompok. Input lebar (`m < n`) dialihkan lewat transpos, lalu kedua himpunan vektor ditukar kembali; kolom yang disapu selalu berada di ruang yang lebih panjang.

**Keputusan rank dan pelengkapan basis.** Ambang rank numerik `ε · max(m, n) · σ_max` dipakai untuk memisahkan kolom yang masih bermakna dari derau pembulatan. Kolom `U` di luar ambang itu dilengkapi dari basis kanonik dengan Gram-Schmidt termodifikasi, bukan dari kolom kerja yang sudah menjadi derau, sehingga `U` tetap ortonormal dan rekonstruksi `UΣVᵀ` benar sampai ambang tersebut. Kandidat dengan norma sisa ≤ 0,5 ditolak karena berarti duplikat kolom yang sudah terpasang. Ketidakkonvergenan 64 sapuan menjadi `NotConverged`, bukan basis parsial, dan pembatalan diperiksa antar-pasangan kolom.

**Kegagalan dan perbaikan (jujur).** Verifikasi pertama pada `8b2e8d7` gagal hanya pada langkah `Check formatting`; `Run clippy` (`-D warnings`) dan `Test workspace` sudah `success`, artinya seluruh tes baru lulus sebelum satu pun baris diformat ulang. Empat koreksi `rustfmt` dari anotasi: tanda tangan `svd_cancellable` ternyata cukup satu baris, literal `NonFiniteIntermediate { row, col }` harus dipecah, dan dua rantai (`rank`, `singular_values`) melewati ambang `chain_width` sehingga dipecah satu metode per baris. Tidak ada toleransi yang dilonggarkan, tidak ada tes yang dihapus.

**Bukti hosted.** Target immutable `6641d5f71e5e155bca44beb6309a80168781cd13`: Rust run [`50450710297`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50450710297) (format, Clippy, workspace tests, NIST, cargo-deny) dan `repository-quality` run [`50450710406`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50450710406) lulus; dua belas check non-skipped hijau, `native-engine` di-skip.

**Status.** C-003.3 `DONE`. Berikutnya C-003.4: deteksi rank eksplisit melalui SVD untuk desain kolinear/hampir singular, ditambah suite adversarial B.5/B.10.
