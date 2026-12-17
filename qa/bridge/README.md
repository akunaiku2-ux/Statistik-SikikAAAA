# Kesiapan bridge

`scripts/check_bridge_readiness.py` memeriksa keberadaan manifest Rust/FFI, Cargo.lock dan tepat satu versi UniFFI, manifest `stat-ffi` dengan `cdylib` dan dependensi langsung UniFFI, antarmuka APP, wrapper/settings/root Gradle, serta tiga properti SDK. Exit 1 berarti satu atau lebih input belum ada. Exit 0 hanya berarti prasyarat tersebut ditemukan; **bukan** verifikasi adanya ekspor UniFFI yang tepat, kompatibilitas API, plugin Gradle, NDK, build, atau binding. Tes dapat dijalankan dengan `python3 -m unittest discover -s qa/bridge -v`.

Belum dibuat modul `engine-bridge` produksi: membuat direktori placeholder dapat menyebabkan APP meng-include modul yang tidak dapat dikompilasi. Saat input hadir, periksa versi binding dari Cargo.lock, plugin dan antarmuka aktual, lalu buat modul dan uji build dengan maupun tanpa Rust, alignment ELF dan pemuatan reflektif. Tidak mengasumsikan koordinat JNA/UniFFI atau ABI yang belum diverifikasi.
