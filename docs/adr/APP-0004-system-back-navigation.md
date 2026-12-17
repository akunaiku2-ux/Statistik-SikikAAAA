# APP-0004: Navigasi kembali antar-workspace

## Keputusan

Dari workspace Analyze, Canvas, atau Output, gesture/tombol Back yang selesai mengembalikan pengguna ke Data; dari Data, penanganan kembali diserahkan kepada Android. Dialog dan sheet menangani Back terlebih dahulu pada jendela mereka. Draf layar tetap di `SaveableStateHolder`, bukan dihapus saat navigasi. Handler predictive back menunggu aliran gesture selesai dan tidak berpindah saat gesture dibatalkan; pemeriksaan workspace saat commit mencegah callback lama memindahkan layar yang sudah berubah.

Pilihan Data sebagai tujuan tetap menghindari tumpukan navigasi tersembunyi untuk empat workspace sejajar. Ini bukan riwayat kunjungan, bukan konfirmasi keluar aplikasi, dan bukan jaminan draf bertahan setelah proses dimatikan. Saat ini tidak ada animasi pratinjau progress predictive back. Interaksi gesture pembatalan, animasi sistem, input keyboard, dan perilaku OEM perlu diuji pada perangkat; tes tombol Back emulator tidak membuktikannya.
