# Status StatForge

Diperbarui 2026-12-16. `main` telah menerima fondasi awal CORE, APP, dan PLATFORM: konfigurasi awal Rust, antarmuka Kotlin, serta guard. Mesin Rust dan proyek Gradle yang dapat dibangun belum tersedia; belum ada APK atau hasil statistik terverifikasi.

Branch PLATFORM menambahkan skema kontrak, generator 36 fixture oracle R untuk tiga metode, pembanding numerik awal, dan tes guard/ELF. Fixture dibuat dan diperiksa secara independen tetapi **belum dibandingkan dengan hasil mesin**. Bridge, CI build, emulator, audit lisensi dependensi dan rilis masih perlu dikerjakan. Lisensi root GPL-3.0 tetap berlaku; kebijakan dependensi dan distribusi dibahas dalam [jawaban ke CORE](requests/from-platform/20261216-to-core-license-policy.md).

Rincian bukti: [PLATFORM](progress/platform.md), [CORE](progress/core.md), [APP](progress/app.md). Status ini belum dihasilkan otomatis.
