# Kesiapan bridge

`scripts/check_bridge_readiness.py` memeriksa keberadaan manifest Rust/FFI, Cargo.lock dan tepat satu versi UniFFI, manifest `stat-ffi` dengan `cdylib` dan dependensi langsung UniFFI, antarmuka APP, wrapper/settings/root Gradle, serta tiga properti SDK. Exit 1 berarti satu atau lebih input belum ada. Exit 0 hanya berarti prasyarat tersebut ditemukan; **bukan** verifikasi adanya ekspor UniFFI yang tepat, kompatibilitas API, plugin Gradle, NDK, build, atau binding. Tes dapat dijalankan dengan `python3 -m unittest discover -s qa/bridge -v`.

Modul `android-app/engine-bridge` telah tersedia. CI menghasilkan binding Kotlin
UniFFI dari host cdylib, membangun ARM64, memeriksa ELF dan APK, dan menjalankan
tes JVM adaptor. Run `50027702204` juga menjalankan binding serta gateway Kotlin
aktual melalui JNA dan cdylib Rust host untuk sample, job summary dan error;
ini **bukan** JNI Android atau hasil perangkat. Verifikasi Android pada emulator
masih terhalang ketiadaan KVM, sebagaimana `docs/blockers/platform.md`.
