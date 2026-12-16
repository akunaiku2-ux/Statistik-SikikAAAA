# Rencana rilis Android

**Belum ada pipeline atau APK rilis.** Sebelum rilis, proyek APP dan mesin CORE harus ada dan dibangun bersama bridge; seluruh hasil berikut harus diperiksa pada artefak yang benar-benar akan didistribusikan:

1. Jalankan tes mesin, aplikasi, kontrak, oracle dan emulator yang relevan; jangan menafsirkan fixture oracle saja sebagai hasil mesin.
2. Periksa tiap `.so` menggunakan `scripts/verify_elf_alignment.sh APK` dan verifikasi juga alignment entri ZIP APK memakai Android build tools yang sesuai. Pemeriksa ELF yang ada **tidak** memverifikasi ZIP alignment.
3. Audit lisensi Cargo dan Gradle, hasilkan atribusi dan penuhi kewajiban distribusi proyek GPL-3.0 serta lisensi pihak ketiga; jangan membundel R ke APK. Kebijakan lisensi proyek tidak diganti oleh daftar lisensi dependensi yang diizinkan.
4. Verifikasi tanda tangan, versi, varian dan ABI APK; sertakan checksum dan catatan rilis. Kunci signing harus dikelola sebagai secret dan tidak boleh di-commit. APK debug-signed hanya artefak pengujian yang diberi label jelas, bukan pengganti rilis produksi.

Nama secret dan konfigurasi penandatanganan belum ditetapkan atau diperiksa; tidak ada klaim bahwa rilis siap didistribusikan.
