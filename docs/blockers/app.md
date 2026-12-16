# Hambatan APP

- Sandbox tidak memiliki JDK, Gradle, Android SDK atau emulator di PATH; build dan tes Android belum dapat dijalankan. Akses keluar dibatasi ke host yang diizinkan lingkungan, sehingga akses langsung ke Google Maven/Android SDK dan Gradle distributions tidak dapat diasumsikan. Perlu memeriksa jalur instalasi resmi yang dapat diakses atau menjalankan build di lingkungan CI yang memiliki toolchain. Ini tidak mencegah pekerjaan kontrak dan dokumentasi.
- Modul native `android-app/engine-bridge` dan mesin belum ada pada commit awal; gunakan antarmuka kontrak dan test double hanya di source set tes. Integrasi nyata belum dapat diuji.
- Pemeriksaan lanjutan: `curl -IL` ke `dl.google.com/dl/android/maven2/...`, `services.gradle.org/versions/current`, dan `repo.maven.apache.org/maven2/` masing-masing gagal `SSL_ERROR_SYSCALL`; tidak ada `javac` maupun `kotlinc`. Wrapper telah ditambahkan tetapi membutuhkan JDK dan akses distribusi Gradle. Tes Android belum dijalankan.
- Runtime Java sementara dari paket npm pihak ketiga dapat menjalankan wrapper, tetapi `JAVA_HOME=/tmp/... ./gradlew testDebugUnitTest` terhenti saat unduh Gradle 9.6.0: `SSLHandshakeException: Remote host terminated the handshake`. Runtime ini hanya alat eksplorasi sementara, bukan dependensi yang dikirim. Google Maven dan SDK tetap tidak tersedia; permintaan validasi tercatat di `docs/requests/from-app/20261216T114500Z-to-platform-android-build.md`.

### Gerbang A0/A1 — percobaan tambahan 2026-12-16

- Perintah tepat `cd android-app && JAVA_HOME=/tmp/statforge-jre/package/jre ./gradlew testDebugUnitTest assembleDebug` dijalankan; gagal sebelum Gradle tersedia dengan `SSLHandshakeException` saat mengunduh `services.gradle.org/distributions/gradle-9.6.0-bin.zip`. Tidak ada tes unit Gradle atau APK yang dihasilkan.
- Alternatif diperiksa: (1) distribusi resmi Gradle di `services.gradle.org` gagal TLS; (2) rilis resmi GitHub meneruskan unduhan ke `objects.githubusercontent.com`, yang juga gagal TLS; (3) paket npm `gradle-dist`/`gradle` yang terdeteksi adalah manajer kecil, bukan distribusi yang dapat dipakai offline. Google Maven `dl.google.com` juga gagal TLS; Android SDK/sdkenv tidak ditemukan. Java sementara melalui npm bisa menjalankan wrapper, tetapi tidak mengatasi jaringan/SDK. Rujukan CI Android dikirim sebelumnya ke PLATFORM; tidak mengklaim CI tersebut tersedia.
- Upaya CI tambahan: draft APP PR #13 dan issue PLATFORM #12 telah dibuat. Workflow Android PR #8 belum tersedia pada `main`; hasil hijau job pada PR itu melewati build Android. Codespaces ditolak oleh izin integrasi (403). Akses Gradle/SDK/Maven dan keberhasilan `testDebugUnitTest assembleDebug` masih belum ada.

### Pembaruan akses CI

- Runner GitHub-hosted berhasil menjalankan `testDebugUnitTest lintDebug assembleDebug` untuk APP SHA `4433107dd21ba0a5776f1151e7e904f429dcc5a8` (run 49802542472). Akses lokal Gradle/SDK di sandbox dan pengunduhan log/APK runner tetap terhalang. Hasil itu spesifik SHA; perubahan berikutnya perlu diuji ulang. Emulator, uji UI/performa, `engine-bridge` nyata dan build release tetap belum terbukti.

### Instrumentasi Android (2026-12-16)
APK instrumentation untuk SHA `7654fd5` berhasil dikompilasi dalam run 49810146323, tetapi runner melaporkan `/dev/kvm` tidak tersedia dan tidak memulai emulator. `connectedDebugAndroidTest`, TalkBack, rotasi dan E2E perangkat belum tervalidasi. Koordinasi alternatif runner pada issue #12; jangan anggap build APK tes sebagai tes perangkat lulus.
- Alternatif software tanpa KVM pada run 49811219767 juga gagal: emulator tidak selesai boot dalam batas runner (`Timeout waiting for emulator to boot`). APK instrumentasi berhasil dibangun, tetapi tidak ada tes perangkat yang dieksekusi. Runner KVM/perangkat alternatif diminta lewat issue #12; run berikutnya masih berjalan.
