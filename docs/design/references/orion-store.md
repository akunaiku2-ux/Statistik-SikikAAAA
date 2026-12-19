# Orion Store — jangkar bahasa visual A0

- **Sumber:** [RookieEnough/Orion-Store](https://github.com/RookieEnough/Orion-Store), commit `2f6ad989af397c4a2e35b23c5997043a2259fe51`; README, repo metadata dan file SPDX menyatakan GPL-3.0.
- **Dibaca:** `README.md`; `app/src/main/java/com/orion/store/ui/{Root.kt,Palettes.kt,Theme.kt,Common.kt,StoreScreen.kt,Gate.kt}`.

## Temuan per aspek

- **README/karakter:** proyek mendeskripsikan native Kotlin/Compose Material 3 Expressive, hierarki storefront, sumber metadata yang dapat ditelusuri, spring motion dan shape morphing. StatForge mengambil *jangkar* berupa karakter kuat tetapi tetap memakai bahasa statistik editorial, bukan storefront, ikon atau brand Orion.
- **Palet/tema/tipografi/bentuk:** `Palettes.kt` memisahkan skema light/dark/dusk/OLED; `Theme.kt` mendukung dynamic color, pilihan palet, tipografi editorial dan mode hitam. `Common.kt` menyediakan bentuk dan `springClick`; `Root.kt` memakai rail/dock adaptif dengan insets. Menunjukkan bahwa skema dark/OLED dan peran aksen dapat diperlakukan sebagai pilihan eksplisit, tetapi skema Orion tidak disalin.
- **Navigasi dan adaptasi:** `Root.kt` memilih dock rail/top/bottom, mengelola system bars/insets dan menyimpan state antar-tab. `StoreScreen.kt` mengubah grid menurut lebar, membatasi lebar konten dan mempertahankan state scroll home/search secara terpisah. Ini mendukung batas lebar bacaan dan state per workspace pada StatForge; implementasi StatForge belum memenuhi semua hal tersebut.
- **Komponen, motion, empty/loading:** `Common.kt` memakai spring press dengan haptic/focus ring; `StoreScreen.kt` membedakan skeleton loading, empty, daftar dan grid; `Gate.kt` menampilkan status, teks, progress bernilai hanya jika ada, serta aksi retry/continue berbeda per state. Prinsip yang diadopsi: aksi/status terlihat, state kosong/loading memiliki narasi, gerak merespons kontrol. Status ini bukan bukti semua jalur Orion telah diaudit.

## Lisensi, batas dan anti-copy

GPL-3.0 tidak kompatibel untuk menyalin kode/aset ke APK StatForge. Tidak menyalin file, ikon, teks, font, bentuk atau kode; hanya prinsip desain tingkat tinggi dicatat. File pilihan merupakan inspeksi sebagian pada commit tersebut, bukan audit seluruh repo dan bukan hasil uji StatForge.
