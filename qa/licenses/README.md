# Pemeriksaan metadata lisensi Cargo

`scripts/check_cargo_licenses.py` menerima keluaran `cargo metadata --all-features --format-version 1`. Ekspresi SPDX diperiksa menggunakan `license-expression` dan daftar permisif Charter A.9. `AND` mensyaratkan setiap lisensi diizinkan, `OR` mensyaratkan setidaknya satu opsi diizinkan; pengecualian SPDX `WITH`, lisensi tidak dikenal, hilang, dan ekspresi tidak valid ditolak. Pemilihan opsi yang dipakai tetap harus didokumentasikan saat distribusi.

Hanya lima crate proyek yang tercantum eksplisit dan berlokasi tepat di direktori workspace yang dikecualikan dari allowlist dependensi; lisensi root GPL tidak diubah. Semua paket lain dalam metadata, termasuk dev/build/target yang tidak tentu masuk APK, diperiksa secara konservatif. Metadata dapat salah atau tidak mencerminkan teks lisensi; tes ini **bukan pengganti** `cargo deny`, audit teks, audit Gradle/APK, advisori, kewajiban distribusi, atau `THIRD_PARTY_LICENSES`.
