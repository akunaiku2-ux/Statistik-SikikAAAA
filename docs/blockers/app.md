# Hambatan APP

- Sandbox tidak memiliki JDK, Gradle, Android SDK atau emulator di PATH; build dan tes Android belum dapat dijalankan. Akses keluar dibatasi ke host yang diizinkan lingkungan, sehingga akses langsung ke Google Maven/Android SDK dan Gradle distributions tidak dapat diasumsikan. Perlu memeriksa jalur instalasi resmi yang dapat diakses atau menjalankan build di lingkungan CI yang memiliki toolchain. Ini tidak mencegah pekerjaan kontrak dan dokumentasi.
- Modul native `android-app/engine-bridge` dan mesin belum ada pada commit awal; gunakan antarmuka kontrak dan test double hanya di source set tes. Integrasi nyata belum dapat diuji.
- Pemeriksaan lanjutan: `curl -IL` ke `dl.google.com/dl/android/maven2/...`, `services.gradle.org/versions/current`, dan `repo.maven.apache.org/maven2/` masing-masing gagal `SSL_ERROR_SYSCALL`; tidak ada `javac` maupun `kotlinc`. Wrapper telah ditambahkan tetapi membutuhkan JDK dan akses distribusi Gradle. Tes Android belum dijalankan.
