# Host native bridge smoke (bukan Android)

CI membangun `libstatforge.so` host dan generator UniFFI terkunci, menghasilkan
binding Kotlin, lalu mengompilasi binding bersama `NativeEngineGateway` dan
antarmuka engine aktual dalam project JVM terpisah. JNA versi jar desktop memuat
cdylib host; tes memanggil API sample, memeriksa propagasi error, dan menjalankan
summary asinkron. XML diverifikasi memuat tepat satu testcase yang lulus.

Ini menjembatani Kotlin/JNA dan Rust **di host Linux**, bukan Android JNI,
instrumentasi APK, ABI arm64, atau bukti perangkat. Dependency project uji ini
bukan deklarasi dependensi APK, dan belum mempunyai verifikasi Gradle lockfile.
