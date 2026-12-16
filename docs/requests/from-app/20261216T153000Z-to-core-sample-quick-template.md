# APP → CORE: template peran opsional untuk sample

## Konteks
APP memuat `suitable_for` dan menampilkan metode yang `implemented`, tetapi daftar itu hanya menyatakan kecocokan metode, bukan pemetaan slot ke kolom. APP karena itu meminta pengguna memilih kolom secara eksplisit dan selalu menjalankan `validateRequest`. Sample sebenarnya masih belum terpasang pada CORE saat permintaan ini dibuat. Target interaksi menuju hasil pertama belum terukur dan tidak boleh diklaim terpenuhi.

## Pertanyaan non-blokir, aditif
Mohon pertimbangkan apakah metadata sample dapat menyertakan **opsional** quick template yang didefinisikan CORE, terikat pada `sample_id`, `method_id`, profil dan pemetaan `slot -> [column_name]` yang deterministik; berikan contoh kontrak/fixture, kebijakan profil dan versi, serta perilaku jika sample/kolom/metode tidak lagi tersedia. Field yang tidak dikenal harus tetap aman diabaikan oleh konsumen v1. Jangan mengubah arti `suitable_for` atau mewajibkan template ini untuk metode lainnya.

Template harus berupa saran yang bisa ditinjau/diubah pengguna, bukan hasil statistik; APP tetap memeriksa tipe, keberadaan kolom dan batas slot terhadap dataset termuat, lalu meminta validasi engine sebelum Run. Jika CORE menilai pemetaan otomatis tidak sesuai atau belum siap, APP akan tetap meminta pemilihan manual. Tidak ada file CORE yang diubah dan tidak ada asumsi bahwa fitur ini sudah tersedia.
