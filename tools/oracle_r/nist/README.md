# NIST StRD Longley

`Longley.dat` adalah salinan dataset dan nilai bersertifikat NIST/ITL StRD, digunakan sebagai data uji, bukan library APK. URL primer NIST tercantum sebagai <https://www.itl.nist.gov/div898/strd/lls/data/LINKS/DATA/Longley.dat> (juga dirujuk dokumentasi publik sktime). Sandbox tidak dapat mengakses domain tersebut. Salinan diambil dari arsip statsmodels pada commit `3867293c498f3cc93265dd48f6762363ea0a7420`: <https://github.com/statsmodels/statsmodels/blob/3867293c498f3cc93265dd48f6762363ea0a7420/archive/regression/data/Longley.dat>. Belum dibandingkan byte-per-byte terhadap server primer.

`fetch_longley.sh OUTPUT` dapat mengunduh sumber primer pada lingkungan berjaringan NIST, tanpa menimpa salinan repo secara otomatis. Verifikasi asal dan hash sebelum mengganti salinan.

SHA-256 salinan saat ini: `228bbb8fe11aef555fdbfbe220231cd5e9928a248bc1c23464562dc2575aea19`.

`Norris.dat` dan `NoInt1.dat` berasal dari salinan NIST pada arsip mathnet-numerics, commit `572ac3a74b09b227360549b80b2d065fd05cda2a`, di `data/NIST/`. Kedua file belum diverifikasi byte-per-byte terhadap server NIST primer; angka terpilih telah dibandingkan dalam CI seperti dijelaskan di bawah. Keduanya digunakan untuk regresi dengan dan tanpa intersep; aturan toleransi sama dengan Longley.

CI run `49792877324` berhasil mengunduh sumber primer NIST dan membandingkan 16 observasi serta tujuh koefisien/standard error secara numerik dengan salinan repo; semuanya cocok. Perbandingan ini tidak memeriksa kesamaan byte atau statistik lain dalam file.

Verifikasi primer untuk Norris dan NoInt1 sekarang dijalankan juga oleh
`ci-nist.yml`: `fetch_simple.sh` hanya menerima dua nama tersebut dan tidak
menimpa file, sementara `compare_simple.py` memeriksa identitas, semua
observasi dan estimasi/standard deviation bersertifikat dengan Decimal eksak.
URL primer dataset: <https://www.itl.nist.gov/div898/strd/lls/data/LINKS/DATA/Norris.dat>
dan <https://www.itl.nist.gov/div898/strd/lls/data/LINKS/DATA/NoInt1.dat>.
Perbandingan ini tidak memeriksa byte keseluruhan atau statistik lain; hasil
CI pada SHA terkait harus diperiksa sebelum menyatakan hasilnya lulus.

CI run `49822733604` lulus pengambilan sumber primer dan perbandingan numerik Norris dan NoInt1, selain Longley. Ini bukan perbandingan byte lengkap atau semua statistik bersertifikat.

`Filip.dat` dan `Wampler1.dat` menambahkan dataset polynomial dengan tingkat
kesulitan tinggi: masing-masing 82 observasi/11 koefisien dan 21 observasi/6
koefisien. Salinan diperoleh dari `data/NIST/` mathnet-numerics commit
`572ac3a74b09b227360549b80b2d065fd05cda2a` (GitHub Contents API); SHA-256:

- Filip: `1e8cb9a4644b1c6a8b1038eb46c59543814fa2a8d1ca31cb833040a75bf6a151`
- Wampler1: `6e86af8620ba02368f0c61ee4065bf00e63e828a1b4914979747195c41e7a976`

`ci-nist.yml` mengambil salinan primer dari NIST dan membandingkan identitas,
setiap observasi serta estimasi dan standard deviation bersertifikat dengan
Decimal eksak. Hasil CI pada commit terkait harus diperiksa sebelum menyebut
verifikasi primer lulus; perbandingan tidak memeriksa seluruh byte/statistik.
Memiliki dataset bukan bukti bahwa engine lulus regresi polynomial ini.

CI PR `50043004839` lulus perbandingan numerik sumber primer Filip dan
Wampler1. Diagnostik `ci-nist-polynomial.yml` tersedia via workflow dispatch:
ia membangun desain pangkat eksplisit dari observasi dan membandingkan job
OLS host terhadap estimasi dan standard deviation NIST (relatif 1e-10 dengan
lantai absolut 1e-10). Diagnostik ini tidak setara batas absolut R-vs-Rust,
JNI, atau verifikasi semua statistik. Periksa hasil run untuk klaim engine.

Diagnostik `50043905889` **gagal** untuk Filip dan Wampler1; bukti contoh dan
reproduksi di [issue #59](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/59).
Kegagalan ini tidak disamarkan sebagai toleransi yang lebih longgar, dan
penyebabnya belum dipastikan. Hanya workflow diagnostik manual yang menjalankan
kedua perbandingan polynomial saat ini; NIST source CI tidak menguji engine.
