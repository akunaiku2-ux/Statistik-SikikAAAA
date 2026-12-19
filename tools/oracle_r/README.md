# Oracle R (pengembangan saja)

`Rscript tools/oracle_r/generate.R OUTPUT_DIRECTORY` menghasilkan 227 kasus deterministik: ringkasan dan eksplorasi deskriptif, distribusi frekuensi, OLS dengan intersep, uji t satu sampel/Welch/berpasangan, korelasi Pearson/Spearman/Kendall/parsial, Shapiro–Wilk, Lilliefors, Anderson–Darling, Levene, Brown–Forsythe, Bartlett, McNemar, Cochran Q, Mantel–Haenszel, Cohen kappa, asosiasi crosstabs, ANOVA satu dan dua arah, Mann–Whitney, Wilcoxon, Kruskal–Wallis, alpha Cronbach, serta PCA. Hanya memerlukan R dan paket `stats` bawaan; serializer JSON khusus menolak nilai tak hingga atau tipe yang tidak didukung. Data dimasukkan lengkap sebagai kolom, bersama sesi R, seed, referensi dan toleransi. Jangan masukkan R atau paketnya ke APK.

Fixture belum merupakan bukti kesesuaian mesin. Nama slot/opsi dan nama hasil adalah **usulan pengujian**, bukan jaminan semantik kontrak (Charter belum menentukan slot, opsi, atau struktur tabel per metode). Sebelum perbandingan, adaptor harus membuka kolom sebagai dataset mesin, mengganti `dataset_id` dengan ID nyata, mencocokkan katalog, serta memetakan tabel hasil ke field `expected`; jangan membandingkan nilai yang tidak memiliki arti identik. Hanya profil neutral dan kasus deterministik saat ini. Referensi untuk profil SPSS/Stata/EViews/SmartPLS, bootstrap dan metode lain belum tersedia. Salinan NIST StRD Longley, Norris dan NoInt1 serta verifikasi sumber primer dijelaskan di `nist/README.md`. Tidak ada klaim cakupan seluruh registri atau hasil mesin.

Job `generate` membuat ulang fixture dan memeriksa reproduksibilitasnya; job `summary-engine` terpisah menjalankan adaptor diferensial host OLS/summary terhadap snapshot, memeriksa kasus tepi serta cakupan katalog. Artefak bersifat sementara; ini bukan pengujian JNI atau cakupan semua metode. Versi R, library dan platform tercatat pada `r_session_info`.

Toleransi referensi saat ini adalah batas absolut `1e-10` dan toleransi relatif `0`; pembanding mendukung kedua parameter, tetapi tidak melonggarkan batas absolut untuk kasus ini.

Untuk Spearman dan Kendall, rujukan R memakai pendekatan asimtotik dua sisi `exact=FALSE` tanpa koreksi kontinuitas; data mencakup nilai seri (ties). P-value Shapiro–Wilk mengikuti `stats::shapiro.test`, bukan referensi independen kedua.

Snapshot `fixtures/` dihasilkan dengan webR 0.6.1, R 4.6.0 pada WebAssembly; masing-masing merekam `sessionInfo` sebenarnya. CI menghasilkan ulang dengan R Linux dan membandingkan dataset, permintaan, serta nilai referensi ke snapshot dengan batas absolut `1e-10`. Perbedaan sesi R sendiri tidak dibandingkan. Ini uji reproduksibilitas referensi, bukan perbandingan dengan mesin.

Dua belas kasus `general.descriptives.summary` menggunakan base R (`mean`, `sd`, dan `quantile(type=7)`), dengan nilai duplikat, panjang data bervariasi, serta system-missing pada sebagian kasus. `qa/engine-probe/check_summary.py` memetakan tabel hasil engine dan membandingkan 11 statistik pada toleransi absolut `1e-10`. Hasil engine nyata dan regenerasi native R harus dikonfirmasi oleh CI; ini bukan tes JNI atau referensi profil lain.

Dua belas kasus `general.descriptives.explore` merekam mean, SD, median, IQR, skewness ter-adjust Fisher–Pearson, excess kurtosis ter-adjust, standard error, dan mean confidence interval. Generator memakai fungsi base R sendiri; belum ada klaim validasi e1071. Comparator juga memeriksa struktur tabel dan histogram engine sebagai kontrak keluaran, tetapi fixture ini **tidak menyediakan referensi numerik histogram R** dan pemeriksaan itu bukan validasi distribusi bin. Snapshot dibuat secara lokal dengan webR 0.6.1/R 4.6.0 dan validator Python lulus 216 fixture, tetapi **belum merupakan bukti GitHub-hosted native R, validasi numerik Rust engine, atau penerimaan engine**. `qa/engine-probe/check_explore.py` menolak fixture/kontrak/tabel yang tidak lengkap dan hanya melewati comparator saat catalog nyata masih `planned`. CI native R serta engine harus mengonfirmasi hasil pada SHA yang diuji.

CI `49826308597` meregenerasi 120 fixture di native R dan lulus 12/12 kasus OLS serta 12/12 deskriptif melalui job Rust nyata. Guard pada run yang sama memastikan setiap ID katalog berstatus implemented memiliki adaptor dan laporan lulus untuk fixture-nya; ini bukan bukti seluruh profil dan kasus tepi.


Selain pembandingan R, run `50000566320` memeriksa estimasi dan standard error
koefisien Norris dan NoInt1 melalui facade Rust host terhadap nilai bersertifikat
NIST dengan toleransi absolut 1e-10. Ini bukan JNI, bukan uji seluruh statistik
NIST, dan tidak membuktikan metode lain atau profil kompatibilitas.

Perluasan berikut menambah 84 referensi (total 204 fixture, 17 metode pada snapshot historis):
korelasi parsial Pearson satu kontrol (residualisasi OLS dan df n-3), alpha
Cronbach mentah, Mann–Whitney dan Wilcoxon berpasangan asimtotik tanpa
koreksi kontinuitas, Kruskal–Wallis, Bartlett, serta nilai eigen dan proporsi
PCA terpusat/terskala (tanpa membandingkan tanda komponen). Dua belas kasus
per metode. Nilai baru dibuat menggunakan R 4.6.0 via webR 0.6.1 wasm;
`r_session_info` fixture mempertahankan platform tersebut. CI native R wajib
meregenerasi dan memeriksa nilai terhadap fixture, bukan mengasumsikan hasil
wasm setara. Referensi planned ini belum membuktikan implementasi engine,
validitas roles/options kontrak final, p-value melalui checker Python, cakupan
profil, atau perilaku JNI. Alpha dan PCA juga bukan pengganti pengujian semua
varian dan kasus tepi.

Validasi native R dan perbandingan reproducibility 204 fixture lulus pada CI
main `50037459290` (merge `a67b1bf`); harness yang sama menunjukkan 24 pass
numerik dan 180 planned, bukan 204 pass numerik.

`generate_multivariate.R` menghasilkan 12 fixture OLS tambahan terpisah dari
204 fixture harness: tiga prediktor dan intersep, dengan empat kasus listwise
missing. Referensi `lm`/`summary.lm` mencakup empat koefisien, empat standard
error, residual df dan R-squared, pada batas **absolut** 1e-10. Fixture awal
dibuat dengan R 4.6.0 webR, dan CI wajib menguji ulang dengan native R serta
menggunakan facade host engine. Mereka belum menyiratkan JNI, profil selain
neutral atau polynomial NIST yang terdokumentasi gagal. Periksa run CI untuk
mengetahui hasil sebelum menyebutnya lulus.

PR CI `50044567580` lulus native R reproducibility dan 12/12 perbandingan
multivariat host pada batas absolut 1e-10, termasuk empat peringatan listwise.
Laporan terpisah dari hitungan harness 204 fixture. Untuk selisih numerik pada
push main, pembuat issue memeriksa ulang expected/toleransi terhadap fixture;
uji mutasi sintetis tidak membuat issue sungguhan. Kesalahan struktural tidak
diklaim sebagai regresi numerik; pembuatan issue aktual belum pernah diuji.

Snapshot branch saat ini menambah 11 kasus R deterministik untuk metode
implemented yang sebelumnya belum memiliki fixture (frekuensi, Lilliefors,
Anderson–Darling, Levene, Brown–Forsythe, McNemar, Cochran Q,
Mantel–Haenszel, Cohen kappa, asosiasi crosstabs, dan ANOVA dua arah), sehingga
generator menghasilkan 227 fixture. Nilai dan dataset disimpan berdasarkan
fungsi R independen; validasi lokal webR 0.6.1/R 4.6.0 mereproduksi seluruh 227
snapshot dan validator Python lulus. Perbandingan terhadap engine Rust masih
menunggu CI; jangan anggap lulus sampai report hosted memverifikasi semua
metode implemented.
