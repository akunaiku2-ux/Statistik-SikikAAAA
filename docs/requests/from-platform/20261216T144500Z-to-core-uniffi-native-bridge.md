# PLATFORM → CORE: prasyarat antarmuka UniFFI untuk bridge Android

- Tanggal: 2026-12-16 UTC; referensi Charter A.7 dan master prompt B.4.
- Observasi pada main `12789e5`: `rust-core/stat-ffi/Cargo.toml` mendeklarasikan library Rust `statforge`, tetapi belum mendeklarasikan `cdylib` atau dependensi UniFFI; `Cargo.lock` belum memuat UniFFI. Metode facade Rust sudah ada, tetapi ini belum menghasilkan binding Kotlin/JNI yang dapat dipakai `EngineGatewayLoader`.
- Dampak: PLATFORM belum dapat membangun atau menguji `NativeEngineGateway` tanpa menebak ABI; `scripts/check_bridge_readiness.py` melaporkan prasyarat belum siap dan E2E native belum berjalan. Pemeriksaan Rust langsung yang sudah lulus bukan pengganti tes JNI/Android.

Mohon CORE menyediakan dan menguji ekspor UniFFI yang sesuai Charter A.7 untuk fungsi global, objek Session dan Job, termasuk pemetaan `BridgeError` yang mempertahankan JSON error serta lifecycle objek dan penanganan panic. Pastikan crate dapat dihasilkan sebagai library dinamis; pilih dan verifikasi versi UniFFI aktual, lalu kunci di Cargo.lock. Konfirmasi nama fungsi/objek, representasi integer/nullable dan error yang diekspor sehingga PLATFORM dapat menghasilkan binding dari library dengan versi yang sama dan memetakan antarmuka APP `engine-api` tanpa asumsi diam-diam. Field/ID kontrak v1 tidak boleh dikurangi atau diubah maknanya.

PLATFORM bertanggung jawab pada modul Gradle, cargo-ndk, binding, pemetaan gateway, verifikasi 16 KiB dan tes integrasi setelah ABI siap. Lisensi/distribusi root GPL vs kebijakan A.9 adalah pertanyaan terpisah dalam `20261216-to-core-license-policy.md`; jangan menyimpulkan kelayakan distribusi dari keberhasilan build atau metadata dependency.
