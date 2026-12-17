# Pilihan lisensi JNA (bukan audit distribusi lengkap)

POM `net.java.dev.jna:jna:5.18.1` memuat deklarasi Apache dan LGPL; POM
sendiri tidak menyatakan hubungan OR secara andal. Pernyataan upstream untuk
versi ini, pada commit tetap [`3c493c1642b1555d541755e0984c968ba6c0f540`](https://github.com/java-native-access/jna/blob/3c493c1642b1555d541755e0984c968ba6c0f540/LICENSE),
secara eksplisit memberikan pilihan **Apache-2.0 OR LGPL-2.1-or-later** kepada
penerima. StatForge memilih **Apache-2.0** untuk koordinat dan versi ini, bukan
LGPL. Parser POM mempertahankan pengecualian terbatas: koordinat tepat ini,
deklarasi langsung tepat dua, Apache yang dikenali serta `LGPL-2.1-or-later`.
Setiap perubahan versi/deklarasi, lisensi tambahan, atau dependensi lain tetap
gagal tertutup bila ada lisensi tidak diizinkan/tidak dikenal.

Bukti upstream yang disalin byte demi byte:
- `jna-5.18.1-LICENSE.txt`, SHA-256 `07c938b23950ab7d47a24ef35f9f5da3a05ae164278dc959ad6994135ed59ff1`.
- [`jna-5.18.1-APACHE-2.0.txt`](https://github.com/java-native-access/jna/blob/3c493c1642b1555d541755e0984c968ba6c0f540/AL2.0), SHA-256 `0d542e0c8804e39aa7f37eb00da5a762149dc682d7829451287e11b938e94594`.

Ini tidak membuktikan integritas AAR yang diresolusikan, isi APK lengkap,
teks/notice semua dependensi, kepatuhan syarat Apache, kompatibilitas GPL proyek,
ataupun persetujuan distribusi. Rekonsiliasi artefak dan kewajiban tetap wajib;
jangan menafsirkan pilihan ini sebagai nasihat hukum atau rilis siap produksi.

## Bukti sumber tambahan, memerlukan rekonsiliasi

CI Cargo `49989769736` mengumpulkan kandidat berkas dari 55 paket metadata;
tujuh belum memiliki berkas license/notice terdeteksi: enam crate UniFFI
0.33.0 dan `r-efi` 7.2.0. Ini **bukan** daftar dependensi yang dipastikan masuk
APK. Untuk membantu pemeriksaan manual, salinan byte berikut berasal dari tag
upstream yang di-resolve ke commit tetap:

- [`uniffi-v0.33.0-MPL-2.0.txt`](uniffi-v0.33.0-MPL-2.0.txt): [LICENSE UniFFI](https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/LICENSE), SHA-256 `1f256ecad192880510e84ad60474eab7589218784b9a50bc7ceee34c2b91f1d5`. Manifest enam crate (`uniffi`, `uniffi_core`, `uniffi_internal_macros`, `uniffi_macros`, `uniffi_meta`, `uniffi_pipeline`) pada commit itu menyatakan MPL-2.0.
- [`r-efi-v7.2.0-AUTHORS.txt`](r-efi-v7.2.0-AUTHORS.txt): [AUTHORS r-efi](https://github.com/r-efi/r-efi/blob/c0371abfefa6e779867c378f62f750747e320ca9/AUTHORS), SHA-256 `cfb1806058da831762bbfd08d2f44da0f4cba49339e0782d8985ed84d42de75e`. [Manifest versi ini](https://github.com/r-efi/r-efi/blob/c0371abfefa6e779867c378f62f750747e320ca9/Cargo.toml) menyatakan `MIT OR Apache-2.0 OR LGPL-2.1-or-later`; berkas AUTHORS memuat pernyataan dan hak cipta. Jika diperlukan untuk distribusi, opsi permisif dan kewajibannya harus ditetapkan secara eksplisit.

Bukti upstream ini belum membandingkan isi arsip crates.io yang ter-resolve,
belum mengidentifikasi dependensi yang benar-benar ditautkan, dan bukan
kesimpulan kepatuhan MPL/MIT/Apache, daftar notice lengkap atau izin distribusi.

## Konsistensi arsip Cargo dan kandidat

`verify_cargo_archive_evidence.py` membandingkan manifest normalisasi dan setiap
berkas sumber yang terkumpul dengan arsip cache crates.io, setelah SHA-256 arsip
sesuai `Cargo.lock`. Arsip yang tidak tersedia ditandai **unverified**, bukan
berhasil. Laporan mencatat hash input metadata, lock, dan laporan sumber; kandidat
native menyertakan laporan dan checksum-nya bersama APK. Run PR `50026015925`
mencocokkan 55 manifest arsip dan berkas lisensi yang berhasil dikumpulkan, 0
arsip tidak tersedia. Tujuh paket tetap tidak memiliki berkas license-like yang
terkumpul: kecocokan manifest **tidak** membuktikan salinan upstream identik
dengan arsip, kecukupan teks lisensi, paket yang tertaut atau izin distribusi.
Checksum lock juga bukan autentikasi asal atau integritas independen lockfile.
