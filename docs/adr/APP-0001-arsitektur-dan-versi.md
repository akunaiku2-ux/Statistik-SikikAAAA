# APP-0001 — fondasi build dan kontrak (provisional)

Tanggal: 2026-12-16; pembaruan status 2026-12-18. Status: versi dan build telah diverifikasi melalui hosted CI; kompatibilitas perangkat fisik/rilis belum diverifikasi.

Proyek memisahkan `engine-api` dan `app`. Jembatan opsional hanya diikutkan saat direktorinya ada; semua interaksi mesin harus berada di dispatcher latar. Produksi tidak menyediakan data palsu. Parser mengabaikan properti JSON baru, menggunakan `ULong` untuk seed kontrak, dan tidak memetakan detail teknis error untuk UI biasa.

Referensi pemilihan versi sementara: konfigurasi resmi [Android compose-samples Reply](https://github.com/android/compose-samples/tree/main/Reply) menyatakan AGP 9.5.3, Kotlin 2.5.0, Compose BOM 2026.12.00, activity-compose 1.13.0, kotlinx serialization 1.13.0, coroutines 1.11.0, compileSdk 37 dan wrapper Gradle 9.6.0. Wrapper disalin dari contoh resmi Apache-2.0 tersebut; berkas wrapper tetap milik Gradle/kontributornya. Penggunaan `targetSdk=37` mengikuti target produk, belum dibuktikan tersedia di SDK sandbox.

Catatan historis saat ADR dibuat: konfigurasi contoh itu sendiri bukan verifikasi artefak Maven/API, dan akses langsung lokal ke `dl.google.com`, `services.gradle.org`, serta `repo.maven.apache.org` gagal TLS. Status telah berubah setelahnya: hosted CI berhasil menyelesaikan Gradle dependencies dan meluluskan test/lint/assemble serta API `MaterialExpressiveTheme`, `MotionScheme.expressive()`, `LoadingIndicator` dan `ButtonGroup` pada candidate `d87b3cf` (Android run 50272827820; compile-test 50272827797). Ini memverifikasi resolusi/build pada konfigurasi CI tersebut, bukan keseluruhan kompatibilitas semua API yang disebut master prompt, lisensi rilis semua transitive dependency, perangkat fisik, signing/distribusi atau kesiapan rilis. JDK/SDK lokal sandbox tetap tidak ada.

## Pembaruan API Expressive dan modularisasi

Sumber AndroidX resmi `androidx-main` commit `c13d38446fc29cd4820ed4a2d4eeff419703cea6` diperiksa melalui GitHub: `MaterialTheme.kt` mendefinisikan `MaterialExpressiveTheme`, `MotionScheme.kt` mendefinisikan `MotionScheme.expressive()`, dan `LoadingIndicator.kt` menandai `LoadingIndicator` dengan `ExperimentalMaterial3ExpressiveApi`. `SplitButtonLayout`, `ButtonGroup` dan `HorizontalFloatingToolbar` juga terdapat pada sumber masing-masing. Ini memverifikasi **keberadaan API pada sumber**, bukan bahwa BOM/artefak yang dipilih telah berhasil diunduh atau kompatibel dengan seluruh kode proyek. Tema awal memakai dua API pertama; indikator, split button, button group dan toolbar belum diintegrasikan.

Modul dipisah menjadi `engine-api`, `core-common`, `core-designsystem`, `feature-data-studio`, `feature-analyze`, `feature-canvas`, `feature-output` dan `app`. Beberapa fungsi yang dipindahkan mempertahankan nama paket lama untuk menghindari perubahan kontrak; pemisahan tanggung jawab dan dependensi perlu diuji lewat Gradle sebelum dianggap stabil. `engine-bridge` tetap opsional dan bukan milik APP.

## Pembaruan compile SDK dan CI

Runner GitHub-hosted berhasil mengunduh Gradle/artefak dan menemukan Compose 1.13.1 memerlukan compile SDK 37.1, bukan 37.0. Modul APP kini membaca `statforge.compileSdk=37` dan `statforge.compileSdkMinor=1` pada DSL compileSdk; properti major tetap kompatibel dengan kontrak bridge. `minSdk=26` dan `targetSdk=37` tidak diubah. Build pada SHA `78799d6` melewati pemeriksaan metadata tetapi gagal di `:app:lintDebug` karena pembacaan konfigurasi Compose; koreksi telah dikirim. Ketersediaan CI untuk SHA berikutnya dan hasil semua task masih harus diverifikasi; tidak mengklaim APK atau uji Android berhasil.

Runner kemudian meluluskan `testDebugUnitTest lintDebug assembleDebug` standalone pada SHA `4433107` (run 49802542472). Ini hanya bukti untuk SHA tersebut; bukan integrasi bridge, uji perangkat, release, atau verifikasi lisensi transitif.

## ABI kandidat Android

Audit debug APK pada SHA `289c0f9` menemukan library untuk arm64-v8a, armeabi-v7a, x86 dan x86_64, sedangkan gerbang kandidat PLATFORM mensyaratkan arm64-v8a saja. APP semula menetapkan arm64-v8a default, lalu mengubahnya agar debug biasa tetap multi-ABI untuk emulator. Build `release` dibatasi arm64-v8a, sedangkan debug kandidat harus memakai `-Pstatforge.arm64Only=true` untuk membatasi ABI. Debug multi-ABI tidak membuktikan bridge native x86_64 tersedia. Pengaturan baru harus diuji ulang lewat Gradle dan audit APK, termasuk 16 KB ELF/ZIP alignment serta signature; jangan mengklaim gerbang lolos sebelum ada bukti SHA baru.
