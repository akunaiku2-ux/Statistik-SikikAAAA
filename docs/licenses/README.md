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

## Bukti sumber tambahan — diverifikasi pada commit upstream

CI Cargo `49989769736` mengumpulkan kandidat berkas dari 55 paket metadata;
tujuh belum memiliki berkas license/notice terdeteksi: enam crate UniFFI
0.33.0 dan `r-efi` 7.2.0. Ini **bukan** daftar dependensi yang dipastikan masuk
APK. Pada 2026-12-18, tarball source dari commit upstream berikut diperiksa
secara langsung; hash tarball hasil unduhan dicatat untuk reproduksi bukti:

- UniFFI commit `39baae76c21fc47603f890d702072254592f7dd8`, tarball SHA-256
  `d39dd2d84bd833e43648618e0dfcd9065fe30cfe8d7265198d9394f95d8d21ba`.
  Parser TOML pada enam manifest (`uniffi`, `uniffi_core`,
  `uniffi_internal_macros`, `uniffi_macros`, `uniffi_meta`, dan
  `uniffi_pipeline`) menemukan versi `0.33.0` dan `license = "MPL-2.0"`.
  [`uniffi-v0.33.0-MPL-2.0.txt`](uniffi-v0.33.0-MPL-2.0.txt) byte-identical
  dengan [`LICENSE`](https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/LICENSE)
  pada tarball tersebut; SHA-256 `1f256ecad192880510e84ad60474eab7589218784b9a50bc7ceee34c2b91f1d5`.
- `r-efi` commit `c0371abfefa6e779867c378f62f750747e320ca9`, tarball SHA-256
  `bd6c53774c344555da4e1047e34a0de2717699232a190aa78a854519bf7efba1`.
  [Manifest](https://github.com/r-efi/r-efi/blob/c0371abfefa6e779867c378f62f750747e320ca9/Cargo.toml)
  menyatakan versi `7.2.0` dan `MIT OR Apache-2.0 OR LGPL-2.1-or-later`.
  Untuk inventori source-evidence awal, StatForge memilih **MIT**; bagian
  `AUTHORS-MIT` dan `COPYRIGHT` dalam [`AUTHORS`](https://github.com/r-efi/r-efi/blob/c0371abfefa6e779867c378f62f750747e320ca9/AUTHORS)
  memuat teks izin MIT serta hak cipta. [`r-efi-v7.2.0-AUTHORS.txt`](r-efi-v7.2.0-AUTHORS.txt)
  byte-identical dengan berkas tarball; SHA-256 `cfb1806058da831762bbfd08d2f44da0f4cba49339e0782d8985ed84d42de75e`.

Pilihan lisensi di atas hanya mencatat dasar source-evidence, bukan mengubah
manifest, menyelesaikan kewajiban MPL/MIT, atau memberi izin distribusi. Bukti
ini masih belum membandingkan isi arsip crates.io yang ter-resolve, belum
mengidentifikasi dependensi yang benar-benar ditautkan ke APK, dan bukan daftar
notice lengkap atau kesimpulan kepatuhan GPL-3.0 versus A.9. Issue #87 tetap
terbuka untuk rekonsiliasi artefak, notice, signing, dan approval distribusi.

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
