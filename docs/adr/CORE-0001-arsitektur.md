# ADR CORE-0001 — Baseline arsitektur dan batas bootstrap

- **Tanggal:** 2026-12-16 (UTC)
- **Status:** diterima untuk keputusan bootstrap; pemilihan dependensi dan implementasi ditangguhkan sampai toolchain dapat diverifikasi.
- **Pemilik:** CORE
- **Konteks:** repositori saat mulai hanya berisi `LICENSE`. Prompt CORE menetapkan workspace lima crate, API UniFFI, Pure Rust, target utama Android `arm64-v8a`, dan keharusan verifikasi versi/lisensi sebelum memilih dependensi. Sandbox ini tidak memiliki Rust/Cargo/NDK, cache crate kosong, dan akses jaringan dibatasi.

## Keputusan

1. **Bentuk workspace tetap mengikuti kontrak.** Implementasi berikutnya menggunakan crate `stat-linalg`, `stat-data`, `stat-engine`, `stat-lang`, dan `stat-ffi` di bawah `rust-core/`. Tidak ada crate atau API alternatif yang mengubah kontrak v1.
2. **Tidak menebak versi atau lisensi crate.** Belum memilih `nalgebra`/`ndarray`/OxiBLAS, Polars atau parser format, maupun UniFFI. Pilihan baru boleh dibuat setelah sumber registry, lisensi semua dependensi transitif, dan kompilasi target Android dapat diverifikasi. Ini sengaja menunda kode yang tidak dapat diuji, bukan menganggap dependensi tersebut sudah tervalidasi.
3. **Numerik dan FFI tetap Pure Rust serta aman.** Implementasi produksi akan menghindari `unsafe` kecuali ada alasan terpusat dan terdokumentasi; tidak ada fallback ke pustaka native berlisensi terlarang. UniFFI proc-macro tetap merupakan pilihan kontrak, tetapi belum ada versi yang dikunci.
4. **Konfigurasi 16 KB disiapkan khusus target ARM64 Android.** `rust-core/.cargo/config.toml` menambahkan argumen linker `-z max-page-size=16384` untuk `aarch64-linux-android`. Konfigurasi ini belum dapat diuji karena linker Android/NDK dan toolchain Rust tidak tersedia; pemeriksaan ELF `readelf -l` tetap wajib sebelum menyatakan dukungan.
5. **Lisensi proyek perlu klarifikasi sebelum metadata crate dibuat.** `LICENSE` yang ada berisi GNU GPL v3, sedangkan Charter membatasi pustaka yang ditautkan ke APK pada lisensi permisif dan melarang GPL. CORE tidak mengubah file milik PLATFORM atau mengasumsikan hak untuk melisensikan ulang. Permintaan klarifikasi dikirim melalui `docs/requests/from-core/`.
6. **Tidak membuat walking skeleton tanpa jalur kompilasi.** Sampai Rust/Cargo tersedia, tidak ditambahkan source produksi atau klaim tes yang tak dapat dibuktikan. Langkah ini menghindari stub dan kode FFI/JSON yang tampak lengkap tetapi belum dapat diverifikasi.

## Alternatif yang dipertimbangkan

- **Memilih crate berdasarkan pengetahuan atau versi tebakan:** ditolak karena bertentangan dengan anti-halusinasi B.7 dan dapat mengunci lisensi/fitur Android yang salah.
- **Mengunduh toolchain dari host di luar allowlist sandbox:** tidak tersedia sebagai opsi pada sesi ini.
- **Meneruskan dengan Kotlin, C/C++, atau pustaka statistik GPL:** ditolak karena berada di luar kepemilikan CORE dan melanggar batas Pure Rust/lisensi Charter.

## Konsekuensi dan tindak lanjut

- Ini menyelesaikan audit awal C0, bukan C0 sepenuhnya dan bukan C1.
- Begitu toolchain dan sumber dependensi terverifikasi tersedia, lanjutkan dengan workspace lima crate, implementasi kalkulasi nyata, katalog metode yang jujur, dan tes B.8.
- `rust-core/.cargo/config.toml` adalah konfigurasi awal; validasi lint, tes, dan alignment 16 KB masih terbuka.
- Status dan bukti audit dicatat di `docs/progress/core.md`; rincian hambatan ada di `docs/blockers/core.md`.
