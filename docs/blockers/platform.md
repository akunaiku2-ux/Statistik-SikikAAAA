# Hambatan PLATFORM

- Checkout awal `main` hanya berisi LICENSE; tidak ada `rust-core/` atau `android-app/`. Build mesin, bridge terintegrasi, APK, tes E2E, dan pembuktian oracle terhadap mesin belum dapat dijalankan. Lanjutkan pekerjaan independen tanpa menunggu.
- R, Cargo, Go/actionlint dan Android SDK tidak ditemukan pada PATH saat audit; pengujian yang memerlukannya belum dijalankan. Belum ada pemeriksaan tiga alternatif instalasi; ini adalah keterbatasan yang perlu ditindaklanjuti, bukan klaim hambatan permanen.
- Tidak ada bukti konfigurasi secret signing atau artefak APK. Rilis belum tersedia.
