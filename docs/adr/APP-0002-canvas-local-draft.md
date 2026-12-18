# APP-0002: Draf lokal sketsa kanvas

Status: diusulkan, implementasi awal; belum divalidasi pada Android.

## Keputusan

Satu sketsa kanvas per instalasi disimpan otomatis sebagai preferensi privat aplikasi. Format internal versi 1 merekam nama konstruk dan pasangan indeks jalur; bukan format proyek `.sforge`, bukan input model engine, dan tidak menyimpan hasil statistik. Penulisan `SharedPreferences.apply()` asinkron; Android dapat memulihkan sketsa setelah proses dihentikan secara normal, tetapi penulisan yang belum selesai tidak dijamin bertahan pada kehilangan daya. Data hilang saat aplikasi dihapus atau datanya dibersihkan; backup sistem dinonaktifkan oleh manifest aplikasi saat ini. Tidak ada sinkronisasi atau enkripsi tambahan. Jangan memasukkan rahasia dalam nama konstruk.

Pembacaan membatasi ukuran, memvalidasi versi, UTF-8, indeks, duplikasi jalur, nama dan jumlah konstruk. Draf rusak atau versi yang tidak dikenal tidak ditimpa otomatis: pengguna perlu memilih penggantian secara eksplisit. Undo/redo adalah riwayat memori terbatas dan tidak bertahan setelah proses mati. Penghapusan konstruk menghapus jalur terkait dan mempertahankan indeks jalur lain. Perubahan hanya menyangkut sketsa APP, tidak memodifikasi dataset atau engine.

## Batasan dan tindak lanjut

Penyimpanan ini tidak memenuhi kebutuhan proyek lengkap, pilihan variabel, posisi/pan/zoom, beberapa draf, ekspor/impor, migrasi versi, atau pemulihan dijamin setelah crash mendadak. Format proyek engine dan penyimpanan yang lebih kuat masih perlu dirancang dan diuji. Uji unit codec ada; uji lifecycle, proses mati, integritas preferensi dan aksesibilitas perangkat masih wajib dijalankan setelah toolchain Android tersedia.

## Pembaruan posisi dan migrasi

Implementasi kini menulis format lokal versi 2 untuk nama, jalur dan koordinat visual ternormalisasi. Pembaca masih menerima versi 1, mengisi posisi awal deterministik, dan menolak seluruh draf versi 2 yang posisi atau strukturnya tidak lengkap, bertumpuk, di luar batas, atau tidak valid. Draf versi mendatang tetap tidak ditimpa otomatis. Posisi dapat diubah melalui seret atau kontrol arah, di-undo, dan diatur ulang; zoom/pan adalah preferensi tampilan sementara, bukan data draf. Ini belum mencakup proyek engine, model SEM, beberapa draf, pertukaran file, pemulihan crash terjamin, atau bukti perangkat. Pilihan variabel kini memiliki keputusan terpisah di APP-0003.

Untuk mencegah instance layar yang kedaluwarsa menimpa draf lain dalam proses aplikasi yang sama, layar memantau perubahan preferensi, memeriksa snapshot sebelum menulis, dan mengunci penyuntingan ketika ada konflik atau kesalahan tulis. Pengguna dapat memuat draf terbaru secara eksplisit; riwayat undo/redo lokal dihapus ketika memuat ulang. Konfirmasi mengganti draf rusak juga tidak berlaku jika draf berubah. Ini bukan kunci atomik antarproses, bukan jaminan durabilitas disk, dan perilaku lifecycle/perangkat masih perlu diuji.
