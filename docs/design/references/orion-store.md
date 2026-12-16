# Orion Store

Sumber: https://github.com/RookieEnough/Orion-Store, commit `2f6ad989af397c4a2e35b23c5997043a2259fe51`; lisensi repositori GPL-3.0. README dan `ui/Root.kt`, `ui/Palettes.kt` diperiksa sebagian lewat API GitHub. Root menampilkan NavigationRail adaptif, perhitungan insets dan animasi; palet memisahkan light/dark/OLED. Adopsi hanya gagasan hierarki, rail, serta mode hitam yang dapat dipilih; **tidak menyalin kode atau aset**. Perilaku HP, animasi lengkap, dan semua state belum diaudit.

Pemeriksaan tambahan `ui/Common.kt` menunjukkan modifier respons tekan berbasis spring dan komponen ber-bentuk bulat. Ini menguatkan arah umpan balik taktil; kode GPL tidak disalin.

Telaah tambahan `StoreScreen.kt` pada commit yang sama: daftar beralih ke grid adaptif sesuai lebar, membatasi lebar konten dan mempertahankan posisi scroll yang terpisah untuk konteks berbeda. Implikasi desain StatForge: state scroll per workspace dan batas lebar bacaan perlu direncanakan; implementasi APP belum memenuhi pola tersebut sepenuhnya. Inspirasi perilaku saja; kode GPL tidak disalin.

Telaah `ui/Theme.kt` pada commit yang sama menemukan cabang warna dinamis, tipografi terskala dan pilihan motion instan ketika animasi dinonaktifkan. Keputusan StatForge: pengurangan gerak harus menjadi persyaratan eksplisit dan konten/status tidak bergantung pada animasi. Ini belum bukti pengaturan reduced-motion StatForge berfungsi; kode dan font Orion tidak disalin.

Telaah `ui/Gate.kt` pada commit yang sama menemukan state yang memisahkan judul, penjelasan, indikator dan aksi berbeda serta persentase hanya saat progress tersedia. Implikasi untuk StatForge: state bridge/job perlu teks dan tindakan sesuai status, dengan pembatalan/retry hanya jika benar-benar dapat dilakukan. Tidak ada kode/aset GPL disalin; seluruh cabang state Orion belum diaudit.
