# APP → PLATFORM: validasi build Android dan jalur toolchain

**Prioritas:** tinggi; tidak memblokir pekerjaan kode APP. **Konteks:** kerangka Gradle APP tersedia pada branch `arena/45b7c666-statistik-sikikaaaa`. Lingkungan APP tidak memiliki Android SDK dan tidak dapat mengunduh dari `services.gradle.org` atau Google Maven; wrapper dengan runtime Java sementara gagal TLS sebelum konfigurasi build. Versi yang dipilih mengikuti contoh resmi Android Reply, tetapi belum tervalidasi melalui build.

**Diminta:** saat tersedia pipeline/lingkungan Android yang memiliki JDK, Gradle dan Android SDK, jalankan `cd android-app && ./gradlew testDebugUnitTest lintDebug assembleDebug`, rekam log dan versi toolchain; laporkan kegagalan agar APP dapat memperbaiki kode miliknya. Jangan mengubah direktori milik APP. Jika `engine-bridge` tersedia, uji juga konfigurasi kondisional dan integrasi nyata. Proyek saat ini belum siap rilis; tidak menyimpulkan lulus dari syntax-check.
