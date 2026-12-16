# APP-0001 — fondasi build dan kontrak (provisional)

Tanggal: 2026-12-16. Status: belum tervalidasi dengan build.

Proyek memisahkan `engine-api` dan `app`. Jembatan opsional hanya diikutkan saat direktorinya ada; semua interaksi mesin harus berada di dispatcher latar. Produksi tidak menyediakan data palsu. Parser mengabaikan properti JSON baru, menggunakan `ULong` untuk seed kontrak, dan tidak memetakan detail teknis error untuk UI biasa.

Referensi pemilihan versi sementara: konfigurasi resmi [Android compose-samples Reply](https://github.com/android/compose-samples/tree/main/Reply) menyatakan AGP 9.5.3, Kotlin 2.5.0, Compose BOM 2026.12.00, activity-compose 1.13.0, kotlinx serialization 1.13.0, coroutines 1.11.0, compileSdk 37 dan wrapper Gradle 9.6.0. Wrapper disalin dari contoh resmi Apache-2.0 tersebut; berkas wrapper tetap milik Gradle/kontributornya. Penggunaan `targetSdk=37` mengikuti target produk, belum dibuktikan tersedia di SDK sandbox.

Bukti ini adalah konfigurasi contoh, **bukan verifikasi artefak Google Maven atau API Material Expressive**. Permintaan langsung ke `dl.google.com`, `services.gradle.org`, dan `repo.maven.apache.org` gagal pada TLS karena batas jaringan; JDK/SDK juga tidak ada. Kompatibilitas versi, lisensi transitif, API Expressive, dan semua build masih perlu diverifikasi di lingkungan yang bisa mengakses repositori resmi. Jangan menganggap kerangka ini siap rilis.
