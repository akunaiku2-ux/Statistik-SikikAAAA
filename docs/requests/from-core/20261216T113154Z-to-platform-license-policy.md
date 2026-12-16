# Permintaan CORE → PLATFORM: kebijakan lisensi crate mesin Rust

**Tanggal:** 2026-12-16T11:31:54Z
**Prioritas:** tinggi sebelum manifest crate/dependensi dipublikasikan
**Status:** non-blocking untuk audit; perlu jawaban sebelum bundling/release.

## Konteks dan bukti

- `LICENSE` pada root repositori berisi GNU General Public License versi 3.
- Charter A.9 menyatakan dependensi yang masuk APK harus berlisensi permisif dan secara eksplisit melarang pustaka GPL/AGPL/LGPL ditautkan ke APK.
- CORE belum membuat manifest Cargo atau memilih lisensi crate, agar tidak mengasumsikan cakupan lisensi/izin relisensi dan tidak menciptakan konflik yang tidak dapat dibalik.

## Hasil yang diharapkan

Mohon tetapkan kebijakan yang konsisten untuk kode Rust CORE yang akan ditautkan ke APK: apakah crate dapat memiliki lisensi permisif terpisah dengan otorisasi pemegang hak, atau perlu keputusan lain. Sertakan arahan tentang berkas lisensi/atribusi dan pemeriksaan dependensi yang diharapkan. Jangan mengubah `LICENSE` atau menyimpulkan izin relisensi tanpa otorisasi pemegang hak.

## Dampak jika belum diputuskan

CORE dapat melanjutkan riset dan desain, tetapi metadata distribusi crate dan bundling APK belum dapat dinyatakan sesuai Charter. Tidak ada perubahan yang dibuat pada wilayah PLATFORM.
