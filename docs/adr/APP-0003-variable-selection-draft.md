# APP-0003 — draf pilihan variabel lokal

Status: implementasi awal, belum divalidasi di perangkat.

Simpan satu pilihan variabel terbaru dalam `SharedPreferences` privat aplikasi saat pengguna mengubah pilihan. Format JSON versi 1 memuat ID metode, hash metadata dataset dan peta slot ke nama kolom; tidak memuat nilai observasi, seed, opsi, hasil, atau sesi mesin. Nama kolom dan metode tetap dapat bersifat sensitif: tidak ada enkripsi tambahan; backup sistem dinonaktifkan pada manifest. Penghapusan data aplikasi atau uninstall menghapus draf. `apply()` menulis asinkron, sehingga kehilangan daya sebelum flush dapat kehilangan perubahan terakhir.

Pemulihan hanya ditawarkan pada metode dan metadata yang cocok, dalam form yang belum memiliki pilihan; filter, bobot, split dan dataset yang terlalu lebar tidak didukung untuk draf ini. Hash mencakup nama dataset, jumlah baris, revisi serta indeks/nama/tipe/measure semua kolom, bukan nilai observasi. Dataset berbeda dapat memiliki metadata yang sama; karena itu pemulihan memerlukan konfirmasi eksplisit dengan peringatan, lalu validasi mesin baru dan Run eksplisit. Opsi, profil dan seed tidak dipulihkan. ID dataset yang berubah saat dibuka ulang tidak sendiri memblokir pemulihan. Snapshot ID/revisi dataset aktif tetap diperiksa pada saat konfirmasi.

Draf rusak atau versi mendatang tidak ditimpa secara diam-diam; pengguna dapat menghapusnya setelah konfirmasi. Draf valid juga dapat dihapus. Hanya satu draf disimpan; perubahan pilihan yang didukung pada form lain menggantikannya. Ini bukan penyimpanan proyek dan belum membuktikan migrasi Android, pemulihan proses, atau perilaku perangkat saat kehilangan daya.
