# Hambatan APP

## Status terkini — 2026-12-18

- Main `cfc57e6` berhasil digabung bersih ke APP branch `82017cf`; ancestry terverifikasi. PR #99 checks wajib lulus (run group 50256999519/50256999514/50256999512/50256999511), `native-engine` skipped; PR tetap terbuka karena DoD belum lengkap.
- Candidate `82017cf` UI run 50257003745 passed 92/0/0/0 XML records dan JNI run 50257003715 passed 8/0/0/0 dengan native smoke terverifikasi, keduanya x86_64 hardware-KVM. Ini bukan ARM64 fisik, TalkBack, benchmark FPS/heap, atau release signoff.
- Boundary chart test 5.000 titik pada `c199d47` masuk suite UI full-run 50254896193 (92/0/0/0), dan tetap ada pada candidate `82017cf` (92/0/0/0). Artifact test gagal diunduh (`EOF`); tidak ada laporan per-test khusus untuk test boundary. Jangan nyatakan benchmark atau kasus itu terisolasi.
- Target sentuh: `2a45613` mengukur visual bounds (Import 116×40dp), bukan hitbox. `f125ada` gagal compile-test (`ExperimentalComposeUiHostApi` unresolved). Kandidat `d23144f` juga gagal compile karena import `click` tertinggal; perbaikan ada pada HEAD `95a6ac1`. PR checks dan dispatch 50261237724 kemudian lulus, termasuk instrumentation x86_64 hardware-KVM dengan summary 93/0/0/0 XML records. Anotasi tidak menyebut kasus target-sentuh secara langsung dan full log tidak dapat diambil (EOF), jadi jangan mengklaim hasil terisolasi dari target sentuh. Dispatch ulang pada docs-only `b44b2a1` (50262835079) status akhirnya tidak dapat diperiksa karena GitHub API rate limit; kode/test tidak berubah sejak code head `95a6ac1`. Belum ada TalkBack/perangkat fisik.
- Blocker DoD: ukur performa/memory nyata, tablet/split-pane dan lifecycle penuh, audit TalkBack/font system/ukuran sentuh, release verification, kajian A0 yang belum lengkap, serta dua Completion Audit. Tidak ada JDK/Gradle/Android SDK/emulator lokal; hosted runner masih jalur yang tersedia untuk build/test.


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
- Pemeriksaan ulang pada `22dbb9f`: `cd android-app && JAVA_HOME=/tmp/statforge-jre/package/jre ./gradlew testDebugUnitTest assembleDebug` tetap gagal sebelum Gradle mulai, `SSLHandshakeException` saat mengunduh distribusi 9.6.0. Ini bukan kegagalan tes proyek dan tidak menggantikan syarat keberhasilan lokal. Diagnosis emulator run 49835129613 diminta ke PLATFORM; baik APP maupun PLATFORM belum dapat mengunduh artefak sehingga penyebab job gagal belum diketahui.
- Run instrumentasi 49947222315 (`2b632ad`) kembali mencapai timeout boot emulator tanpa KVM sebelum skrip tes mulai; annotation melaporkan nol kasus. APK tes terkompilasi tetapi UI, TalkBack dan JNI tetap belum tervalidasi pada perangkat.

- Pemeriksaan terbaru dengan JDK sementara 17 dari npm dan perintah `./gradlew testDebugUnitTest assembleDebug` tetap gagal saat mengunduh Gradle 9.6.0 karena `SSLHandshakeException`/EOF, sebelum menjalankan tes. Android SDK dan repositori Google tetap tidak tersedia secara lokal. Dispatch CI untuk `3552489` ditolak HTTP 403 rate limit API GitHub; perlu mencoba lagi setelah batas pulih.

### Pembaruan emulator dan JNI

- Hambatan emulator pada catatan historis di atas tidak lagi menyeluruh: PLATFORM berhasil menjalankan suite Compose dengan gateway palsu pada emulator x86_64 (50111799556, `df090cc`: 62 rekaman lulus, nol gagal/error/skipped) serta satu smoke JNI independen nyata (50111728765, `14302ee`: satu rekaman lulus). Ini tidak menghapus kebutuhan pengujian fisik arm64, TalkBack, font sistem, performa, lifecycle dan cakupan JNI/metode yang lebih luas. Unduh artefak/log penuh tetap gagal EOF di sandbox; bukti diambil dari anotasi dan status CI.

### Dispatch emulator untuk kandidat terbaru (2026-12-18)

- Kandidat `ebe3b45` PR hosted CI lulus termasuk compile-test, tetapi tidak menjalankan `connectedDebugAndroidTest`. Menjalankan `gh workflow run ci-cross-agent.yml --ref main -f target=app -f instrumentation=true -f software_emulation=true -f commit_sha=<sha>` untuk kandidat tersebut gagal HTTP 403 API rate limit; percobaan kembali untuk UI + JNI pada branch head terbaru juga menerima 403. `gh run list`/`gh run watch` berbasis REST terkena rate limit pula; GraphQL `gh pr view`/check-suite masih dapat memeriksa PR CI. Sandbox lokal tidak memiliki `java`, `adb`, emulator atau SDK (pemeriksaan sebelumnya dicatat di atas), sehingga tidak dapat menggantikan emulator KVM.
- Fallback tetap berjalan: exact candidate `ec296fe` sebelumnya memiliki 89/0/0/0 UI records pada KVM (50239795606) dan JNI smoke independen terpilih 6/0/0/0 (50240924007), tetapi keduanya mendahului guard impor dan tes 320 dp/fontScale 2 / 3-tap template. Uji unit, compile-test dan build PR terus digunakan; tidak diklaim sebagai eksekusi UI/JNI terbaru. Coba ulang dispatch setelah reset throttle, tanpa menunggu sebelum melanjutkan kerja APP.

### Exact-head instrumentasi `9b60bcd` (2026-12-18)

- PR unit/lint/debug/build and guard/audit checks passed; native-engine job skipped. UI selected-emulator workflow 50250767008 passed 8 XML records on x86_64 hardware KVM, including the explicit Quick Template three-action path. This is not full-suite coverage.
- Independent JNI-smoke workflow 50250766522 failed instrumentation with 89 passed / 2 failed XML records. Failures: compact/large-text import test lacks `ActivityResultRegistryOwner` because test overrides `LocalContext`; missing-code confirmation test checks immediately after click with no dialog composition wait. A test-only correction has been made: retain real activity context, localize resources/config separately, and await the dialog test tag. Must rerun exact resulting commit before claiming repaired; JNI smoke has not passed on `9b60bcd`.

### Rerun setelah perbaikan test — code SHA `02d5669` (2026-12-18)

- Semua PR checks untuk code SHA `02d5669bb9978bc2b6b9e69fb5f86c2ff3002196` lulus kecuali `native-engine` yang dilewati. UI full-run 50251893853 lulus pada emulator x86_64 hardware KVM: 91/0/0/0 XML records. `sampleQuickTemplateReachesFirstResultInThreeTaps`, tes disclosure dan tes konfirmasi missing tercatat lulus. Ini bukti satu run, bukan jaminan kestabilan/perangkat fisik.
- JNI run 50251893672 lulus pada x86_64 hardware KVM: 8/0/0/0 XML records dan step memverifikasi independent native bridge smoke. Cakupan terpilih tidak menyatakan seluruh metode, ARM64 fisik, TalkBack, benchmark/memory atau release sign-off lulus.
- Perbaikan `LocalContext` dan dialog test kini terverifikasi pada kedua rerun; kegagalan run lama `9b60bcd` tetap dicatat sebagai sejarah, bukan status terbaru. APK release signing, accessibility/performance/rotasi menyeluruh, dua completion audit dan seluruh APP DoD masih terbuka.
