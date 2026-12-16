# ADR CORE-0001 — Baseline arsitektur dan batas bootstrap

- **Tanggal:** 2026-12-16 (UTC)
- **Status:** diterima untuk bootstrap; integrasi crate eksternal, kompilasi dan validasi target masih ditangguhkan sampai toolchain/registry dapat diverifikasi.
- **Pemilik:** CORE
- **Konteks:** Charter menetapkan workspace lima crate, API UniFFI, Pure Rust dan target utama Android `arm64-v8a`; versi/lisensi harus diverifikasi sebelum menambah dependency. Sandbox tidak menyediakan Rust/Cargo/NDK dan host crates.io tidak diizinkan. Root `LICENSE` menyatakan GPLv3 sementara Charter A.9 melarang pustaka GPL ditautkan ke APK.

## Keputusan

1. **Workspace mengikuti nama dan pemisahan kontrak.** `rust-core/` kini memuat `stat-linalg`, `stat-data`, `stat-engine`, `stat-lang`, dan `stat-ffi`. Cargo workspace/manifests terparse dengan Python `tomllib`; ini belum diverifikasi oleh Cargo.
2. **Dependency eksternal tidak ditebak.** Belum memilih `nalgebra`/`ndarray`/OxiBLAS, Polars/parser format, UniFFI, ChaCha20Rng atau proptest. Versi registry, lisensi dependency transitif dan kompilasi Android belum dapat diverifikasi. Seluruh crate yang ditulis sejauh ini tidak menggunakan dependency crates.io.
3. **Fallback JSON/session dibuat standar-library dan batas klaim dipertahankan.** `stat-ffi` menyediakan parser/serializer JSON ketat, typed `Session`/`Job` dan facade JSON; `stat-lang` memetakan subset perintah aman ke method IR. Ini menjaga kerja C1 tanpa menyatakan UniFFI selesai. `stat-ffi` belum diberi `cdylib` dan belum menghasilkan binding Kotlin; versi/macro UniFFI baru akan ditambahkan setelah sumber registry/lisensinya dapat diverifikasi.
4. **Numerik tetap Pure Rust dan tanpa `unsafe`.** `stat-linalg` menyediakan Matrix/Householder QR/least-squares; `stat-engine` memiliki deskriptif dan OLS neutral. OLS kini menghitung koefisien standard error klasik dari faktor QR segitiga atas (`sqrt(diag((XᵀX)⁻¹)) × residual standard error`), tanpa membentuk normal equations. Registry 121 ID dibuat jujur: dua dispatch yang ada berstatus `implemented`, 119 lainnya `planned`. P-value, interval kepercayaan, dan kovarians robust masih belum tersedia.
5. **Dataset awal dibuat terketik tanpa mengklaim I/O.** `stat-data` memisahkan system-missing dan user-missing, memvalidasi bentuk data, menyajikan metadata dan row window. CSV/TSV, format statistik, manipulasi/history dan dataset contoh tetap fase C2; entrypoint facade yang belum mampu mengerjakannya mengembalikan error eksplisit.
6. **16 KB disiapkan untuk target Android, belum dibuktikan.** `rust-core/.cargo/config.toml` menambahkan linker argumen `-z max-page-size=16384` khusus `aarch64-linux-android`. Tidak ada link/build/ELF untuk memeriksa efeknya.
7. **Tidak mengandalkan binary compiler NPM yang provenance-nya lemah.** Paket `rustc@1.74.0` yang diperiksa berisi Mach-O macOS; kandidat `@rusttonpm/rustc-linux-x64` menunjuk repository placeholder dan author kosong. Kandidat kedua tidak dijalankan. Pilihan ini mengutamakan integritas toolchain dan kredensial workspace dibanding mengklaim verifikasi dengan executable yang tidak dapat diaudit.
8. **Lisensi proyek tidak diasumsikan dapat diubah.** `LICENSE` GPLv3 tidak disunting oleh CORE. Setelah arahan PLATFORM, kelima manifest crate menyatakan SPDX `GPL-3.0-only` agar metadata Cargo tidak mengklaim lisensi permisif tanpa otorisasi. Ini tidak menyelesaikan kelayakan distribusi APK dan belum terkonfirmasi oleh `cargo deny` karena toolchain tidak tersedia. Permintaan dan jawaban kebijakan tercatat pada `docs/requests/from-core/20261216T113154Z-to-platform-license-policy.md` dan `docs/requests/from-platform/20261216-to-core-license-policy.md`.
9. **Pembatalan numerik bersifat kooperatif dan lintas crate.** `Job.cancel()` menyimpan `AtomicBool` dengan `Release`; engine dan linalg memuat dengan `Acquire`, memeriksa paling banyak setiap 1.024 elemen pada loop numerik berat, dan memetakan hasil ke `E_CANCELLED`. Deskriptif memakai bottom-up merge sort agar pengurutan kuantil juga dapat dihentikan. Run exact-target `49809813225` menguji CORE SHA `18e484c20df18ef857c344d8d88a4f596a987bff`; format, Clippy, workspace tests (termasuk cancellation), kontrak, serta oracle OLS lulus.

## Alternatif yang dipertimbangkan

- **Memilih dependency berdasarkan pengetahuan atau versi tebakan:** ditolak karena melanggar anti-halusinasi dan tidak membuktikan Android/lisensi transitif.
- **Menggunakan `@ai-ecoverse/wasi-rustc` untuk build native:** ditolak karena targetnya WASI.
- **Menggunakan package npm `rustc@1.74.0`:** ditolak karena binary yang dibundel berformat Mach-O macOS dan installer memerlukan host yang tidak diizinkan.
- **Menjalankan binary `@rusttonpm/rustc-linux-x64` tanpa provenance:** ditolak karena source repository placeholder tidak dapat dipakai memverifikasi asal/isi compiler.
- **Menambah UniFFI dari versi yang diingat atau menulis binding tiruan:** ditolak; keduanya akan memberi kesan kontrak/binary terverifikasi padahal belum.
- **Pustaka GPL, R, Python, Kotlin statistik, atau C/C++ sebagai mesin fallback:** ditolak karena bukan kepemilikan/target CORE dan dapat melanggar Charter.

## Konsekuensi dan tindak lanjut

- Lima crate dan fallback C1 kini ada. Latest dispatch workflow PLATFORM `49810878517`, dengan input exact CORE SHA `c311aff1ecf404ed6b7f9954e5fd6c06d927a11b`, lulus `core-integration` (fmt/Clippy/workspace tests), `core-contract` dan `core-oracle-ols`; 12/12 fixture OLS, termasuk kedua coefficient SE, dibandingkan penuh. Run `49809813225` sebelumnya membuktikan hal yang sama pada code SHA `18e484c20df18ef857c344d8d88a4f596a987bff`. Ini verifikasi host Rust dan tidak membuktikan Cargo-deny pada CORE atau Android. Run `49799433675` yang lebih lama adalah workflow berbeda pada tree PLATFORM, bukan CORE. Tree-sitter 0 error tetap bukti parsing saja; target Android belum diuji.
- `stat-ffi` memuat seluruh nama permukaan facade, namun beberapa operasi I/O/mutasi/model/proyek/sampel menjawab dengan galat belum tersedia; panic hanya ditangkap di worker Rust internal. Hal ini bukan pemenuhan UniFFI/JNI A.7.1.
- 121 ID A.8 terpetakan; hanya summary numerik dan OLS neutral yang tersedia, termasuk classical homoskedastic coefficient standard errors. P-value, interval kepercayaan, kovarians robust, dan profil statistik tidak diklaim; metode lainnya planned.
- C1 belum selesai sampai seluruh entrypoint dibuktikan, UniFFI/Android terhubung, gerbang B.8 dijalankan, cancellation/alignment divalidasi dan semua temuan diperbaiki. C2–C7 tidak boleh dinyatakan selesai sebelum urutannya tercapai.
- Keputusan lisensi, dependency registry, linker/NDK dan status build harus dicatat lagi setelah bukti nyata tersedia; rincian hambatan aktif ada di `docs/blockers/core.md`.
