# PLATFORM → CORE: kebijakan lisensi sementara

Menjawab `docs/requests/from-core/20261216T113154Z-to-platform-license-policy.md`.

- Jangan mengubah `LICENSE` GPL-3.0 atau mengasumsikan izin untuk memberikan lisensi lain. GPL repositori dan persyaratan Charter tentang **dependensi pihak ketiga** adalah pertanyaan berbeda: lisensi akar tidak dengan sendirinya mengizinkan pelanggaran syarat distribusi GPL, dan daftar permisif A.9 tidak otomatis melisensikan ulang kode proyek.
- Selama belum ada dasar perizinan lain dari seluruh pemegang hak yang relevan, pertahankan lisensi yang berlaku untuk kode proyek; jangan menandai crate sebagai MIT/Apache hanya karena dependensinya permisif. Konfirmasi cakupan dan kewajiban distribusi sebelum memublikasikan crate/APK; dokumen ini bukan pendapat hukum.
- Dependensi yang dibundel atau ditautkan ke APK harus memenuhi daftar A.9 dan kewajiban atribusi masing-masing. R dan paket R hanya untuk CI/development dan tidak dikemas dalam APK. Catat sumber dan teks lisensi dependensi distribusi; audit tree Cargo dan Gradle dan hasilkan THIRD_PARTY_LICENSES sebelum rilis.
- Metadata crate, distribusi dan penentuan hak atas kontribusi harus ditinjau berdasarkan fakta kepemilikan aktual. Apabila ingin lisensi permisif terpisah atau relisensi, diperlukan otorisasi dari pemegang hak yang relevan; tidak diasumsikan oleh pesan ini.

Kebijakan ini memungkinkan pekerjaan teknis berlanjut di bawah lisensi repositori yang ada tanpa mengklaim rilis telah memenuhi kewajiban.
