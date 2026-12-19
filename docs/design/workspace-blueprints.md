# StatForge — spesifikasi workspace dan state

Ini keputusan desain APP, **bukan** pernyataan bahwa semuanya telah diimplementasikan atau lulus pengujian. Referensi, keterbatasan observasi, dan lisensi ada di `references/`; token ada di `design-language.md`. Tidak ada kode atau aset referensi GPL yang disalin.

## Kerangka adaptif

- Lebar kurang dari 600dp: satu alur utama, navigasi bawah berlabel, aksi utama setelah konteksnya, sheet/dialog untuk inspeksi. Layar 320dp dan font besar harus dapat menggulir, bukan mengecilkan teks. Implementasi kini memakai pill buatan dari `Surface` + `selectable` tab semantics, dengan item sekurangnya 48dp dan insets navigasi sistem; tes emulator exact candidate masih diperlukan sebelum klaim perilaku/ergonomi.
- Lebar 600dp atau lebih: rail berlabel di kiri dan area konten dengan lebar bacaan terkendali. Target akhir adalah daftar/konten dua panel pada ruang yang cukup, bukan dua panel yang dipaksa sempit. Implementasi saat ini baru rail, belum split-pane/WindowSizeClass atau validasi foldable.
- Empat tujuan stabil: Data, Analyze, Model Canvas, Output. State tiap tujuan dipertahankan saat berpindah bila aman; dataset dan job dimiliki controller/ViewModel. Rotasi tidak boleh menggandakan job atau mengubah dataset. Draft lokal tidak boleh disajikan sebagai proyek engine.
- Hirarki: nama workspace → konteks aktif/status → aksi primer → detail; tampilkan teks status bersama warna. Gunakan permukaan dan bentuk Material menurut peran, bukan satu kartu identik untuk setiap elemen. Ruang hasil statistik lebih penting daripada dekorasi.

## Peta state yang wajib dibedakan

| State | Presentasi dan aksi yang dirancang | Batas saat ini |
|---|---|---|
| Engine disiapkan | Indikator loading dengan teks; jangan aktifkan aksi yang butuh sesi | Progress tahap init belum detail |
| Bridge tidak ada | Jelaskan bahwa build tidak memiliki mesin; jangan tampilkan angka palsu | Perlu jalur retry yang aman terhadap sesi/gagal |
| Bridge gagal | Pesan yang dapat dipahami; jangan tampilkan detail teknis mentah | Pemulihan sesi dan audit pesan masih parsial |
| Tidak ada dataset | Petunjuk impor atau sample; sample datang dari katalog | Sample CORE dan bridge nyata belum diuji |
| Window kosong/gagal | Bedakan dataset 0 baris dari kegagalan fetch; tawarkan retry pada gagal | Footer/pesan penyebab spesifik masih perlu audit |
| Form belum lengkap | Tunjukkan slot/opsi yang perlu diperbaiki; jangan aktifkan Run | Rincian per-slot dan aksi fix engine belum lengkap |
| Validasi berlangsung/gagal | Teks status dan alasan; respons usang tidak boleh mengaktifkan Run | Aksi fix hanya label karena kontrak tindakan belum stabil |
| Job berjalan | Progress aktual bila tersedia dan batal; UI tetap responsif | Latensi/perilaku perangkat belum diuji |
| Job gagal/dibatalkan | Pesan lokal yang aman; jangan buat hasil baru | Pemulihan output sebelumnya perlu audit khusus |
| Hasil kosong/tidak dikenal | Hasil kosong jelas; tipe blok/seri asing ditandai, tidak ditebak | Detail kompleks tertentu belum dirender |
| Dialog dokumen dibatalkan/kedaluwarsa | Jangan menulis ke lokasi lain atau mengekspor dataset/revisi berbeda; beri alasan saat terjadi mismatch | Alur SAF pada perangkat belum diverifikasi |
| Draft lokal rusak | Jangan menimpa otomatis; tampilkan pemulihan eksplisit | Konflik sketsa dalam satu proses dideteksi, tetapi perilaku multi-window/lifecycle perangkat dan lintas proses belum terbukti |

## Rancangan alur dan kontrol

**Data.** Impor memilih dokumen, menyalin streaming ke ruang privat dengan cadangan ruang, lalu meminta engine membuka file. Grid meminta maksimal satu window baris/kolom sekaligus; nomor baris dan nama kolom harus tetap dapat diidentifikasi. Nilai user-missing mempertahankan nilai tersimpan dan tanda, sistem-missing berbeda; inspeksi sel memberikan teks yang dapat dipilih serta pemberitahuan bila preview terbatas. Saat sample tersedia, tampilkan rekomendasi berdasarkan `suitable_for` dan status `implemented` dari katalog, tidak memilih variabel diam-diam. Inspector kolom memisahkan metadata dari statistik yang dikembalikan engine. Transform/edit belum dapat diaktifkan tanpa kontrak operasi yang dapat divalidasi.

**Analyze.** Cari metode berdasarkan ID, judul kedua bahasa, tier atau keluarga; katalog dikelompokkan tier/keluarga dan planned tidak dapat dipilih. Profil dan opsi memakai default katalog untuk profil terpilih, bukan angka hasil rekaan. Setiap slot membuka `ModalBottomSheet` yang menampilkan pilihan kompatibel, pencarian/paging, dan pilihan tersimpan yang dapat dilepas meski tersembunyi oleh pencarian. Perubahan pilihan langsung berlaku; tombol Selesai menutup panel, bukan membatalkan perubahan. `validateRequest` menentukan kesiapan Run. Mode ahli boleh menyembunyikan opsi valid, tetapi kesalahan yang tersembunyi harus tetap muncul. Konsol memiliki sumber terpisah untuk tiap bahasa; tombol Run mengikuti status katalog dan tidak mengklaim dukungan penuh untuk subset.

**Model Canvas.** Sketsa lokal mencakup nama konstruk, jalur berarah dan posisi, dengan daftar teks setara diagram, drag/snap, kontrol posisi, zoom/pan gulir, tata otomatis, ubah nama, hapus dan riwayat lokal. Tujuan selanjutnya adalah pinch zoom, indikator dan mode konstruk, validasi model, badges hasil, import/export dan pemetaan `request.model`. Jangan menyamakan sketsa dengan estimasi SEM atau proyek `.sforge`.

**Output.** Tampilkan metode, profil, seed, versi dan opsi efektif yang benar-benar diberikan engine; sumber perintah ditampilkan bila valid. Kartu memisahkan judul/rincian dan dapat dilipat. Tabel menggunakan angka tabular, baris berhalaman, catatan dan ekspor melalui engine. Grafik menampilkan gap untuk missing dan menyatakan anotasi/koordinat yang belum didukung; jangan menawarkan SVG yang diam-diam membuang data. Model result read-only menyajikan nilai skalar per konstruk/jalur tanpa menghitung atau menafsirkan koefisien. Rujukan memisahkan sitasi, alasan, status verifikasi dan tautan eksternal.

## Aksesibilitas dan verifikasi

- Minimum 48dp untuk target interaktif, urutan fokus logis, label per kontrol yang mengidentifikasi konteks, dan status yang tidak bergantung pada warna. Grafik harus memiliki alternatif teks/nilai; diagram kanvas memiliki daftar konstruksi/jalur yang dapat dioperasikan tanpa gestur.
- Uji kombinasi HP kecil, tablet, mode gelap/dinamis, RTL bila didukung, skala font dan TalkBack; uji picker, rotasi, tombol batal, pemulihan kesalahan dan teks panjang. Tidak satu pun pemeriksaan ini boleh dianggap lulus dari inspeksi source atau kompilasi semata.
- Periksa kontras setiap pasangan aktual dan dynamic color; empat pasangan fallback yang telah dihitung tertera di `design-language.md`. Pengukuran UI/frame rate dan aksesibilitas perangkat masih diperlukan.

### Motion dan state kosong

Animasi adalah umpan balik sekunder, bukan syarat memahami operasi. Target implementasi adalah menghormati preferensi pengurangan gerak, mempertahankan label dan status ketika motion dimatikan, serta menghindari progress palsu. Inspirasi pilihan motion instan dicatat di referensi Orion. Untuk state kosong dan loading, ikon dekoratif tidak boleh menjadi satu-satunya penjelasan; teks menyatakan konteks dan aksi berikutnya. Inspirasi contoh Rhythm/Jetcaster dicatat beserta lisensinya. Pengujian reduced motion dan pembaca layar APP masih terbuka.

### Inspector kolom: hirarki tindakan metadata

Inspector memprioritaskan identitas, profil dan metadata untuk dibaca. Tindakan mutasi dikelompokkan di bawah pengungkapan eksplisit **Edit pengaturan kolom**, bukan seluruhnya ditampilkan sebagai deretan tombol sejak awal. Aksi label/kode missing pada daftar hanya muncul ketika kelompok ini dibuka; pembacaan metadata tetap tersedia tanpa masuk mode edit. Ini keputusan hierarki, bukan bukti uji TalkBack, ukuran font, atau ergonomi perangkat; semua perubahan tetap memerlukan tinjauan/konfirmasi terpisah.

The data grid pins its column-header row during vertical scrolling and keeps row numbers visible during horizontal scrolling; column headers and values share the same horizontal position. Column paging remains separate from scrolling.
