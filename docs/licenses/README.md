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
