# Kandidat build Android

`release.yml` dipicu oleh perubahan terkait pada `main` dan tag `v*`; run rilis yang sedang berjalan tidak dibatalkan oleh commit baru. Jika proyek Gradle belum lengkap, workflow secara eksplisit melewati build. **Belum ada APK nyata atau rilis produksi yang dibuktikan.**

Bila proyek tersedia, `scripts/release_apk.sh` membuat satu kandidat arm64, memeriksa semua segmen ELF 16 KB, ZIP alignment dengan `zipalign -c -P 16`, tanda tangan menggunakan `apksigner verify`, dan SHA-256. Artefak serta catatan dari tiga file progres disimpan tujuh hari. Tanpa secret, yang dibangun hanya APK **debug-signed** berlabel pengujian. Dengan keempat secret, workflow membangun release, melakukan zipalign, menandatangani kandidat, dan menghapus keystore sementara. Konfigurasi secret parsial gagal; secret tidak diteruskan ke proses Gradle.

Secret repositori yang diperlukan untuk kandidat release-signed:
- `STATFORGE_KEYSTORE_BASE64`: isi berkas keystore yang dienkode base64.
- `STATFORGE_KEY_ALIAS`: alias kunci.
- `STATFORGE_STORE_PASSWORD`: kata sandi keystore.
- `STATFORGE_KEY_PASSWORD`: kata sandi kunci.

Jangan masukkan secret ke Git. Nama secret ini belum diuji dengan keystore nyata. Tes lokal menggunakan alat signing/zipalign palsu untuk memeriksa alur dan pembersihan, **bukan** menguji kriptografi atau APK nyata. Workflow mengunggah kandidat sebagai artefak Actions, tidak otomatis mempublikasikan GitHub Release. Sebelum distribusi: selesaikan tes mesin/aplikasi/kontrak/oracle/emulator, audit Cargo dan Gradle, hasilkan `THIRD_PARTY_LICENSES`, serta penuhi kewajiban GPL dan lisensi pihak ketiga. R atau pustakanya tidak boleh masuk APK.
