# Oracle R (pengembangan saja)

`Rscript tools/oracle_r/generate.R OUTPUT_DIRECTORY` menghasilkan 72 kasus deterministik: regresi OLS dengan intersep, uji t satu sampel, Welch dua sampel dan berpasangan, korelasi Pearson, serta ANOVA satu arah. Hanya memerlukan R dan paket `stats` bawaan; serializer JSON khusus menolak nilai tak hingga atau tipe yang tidak didukung. Data dimasukkan lengkap sebagai kolom, bersama sesi R, seed, referensi dan toleransi. Jangan masukkan R atau paketnya ke APK.

Fixture belum merupakan bukti kesesuaian mesin. Nama slot/opsi dan nama hasil adalah **usulan pengujian**, bukan jaminan semantik kontrak (Charter belum menentukan slot, opsi, atau struktur tabel per metode). Sebelum perbandingan, adaptor harus membuka kolom sebagai dataset mesin, mengganti `dataset_id` dengan ID nyata, mencocokkan katalog, serta memetakan tabel hasil ke field `expected`; jangan membandingkan nilai yang tidak memiliki arti identik. Hanya profil neutral dan kasus deterministik saat ini. Referensi untuk profil SPSS/Stata/EViews/SmartPLS, NIST StRD, bootstrap dan metode lain belum tersedia. Tidak ada klaim cakupan seluruh registri atau hasil mesin.

CI membuat ulang fixture dan memeriksa validitas numerik sederhana; artefak bersifat sementara, bukan pengganti harness diferensial. Versi R, library dan platform tercatat pada `r_session_info`.

Toleransi referensi saat ini adalah batas absolut `1e-10` dan toleransi relatif `0`; pembanding mendukung kedua parameter, tetapi tidak melonggarkan batas absolut untuk kasus ini.
