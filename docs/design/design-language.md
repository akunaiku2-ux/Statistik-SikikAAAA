# Bahasa desain StatForge — baseline A0

**Status:** spesifikasi dan kajian enam referensi A0 diperbarui 2026-12-16. Catatan tiap sumber ada di `references/`. Lima sumber kode/repo diperiksa pada commit yang dipatok; untuk situs `getartcraft.com`, prosedur alternatif (repo produk resmi dan mirror statis GitHub) dipakai dan keterbatasan live dicatat. Ini menutup langkah *studi desain A0 melalui jalur yang tersedia*, bukan bukti implementasi penuh, aksesibilitas runtime, atau audit perangkat.

## 1. Tujuan produk dan karakter

StatForge adalah alat statistik akademik, sehingga visual harus menegaskan **presisi, keterlacakan, dan tindakan yang dapat dibatalkan**. Angka, tabel, status engine dan peringatan mendahului dekorasi. Pemula melihat ringkasan/metode yang dapat dipahami; pengguna ahli dapat membuka opsi, sintaks dan detail teknis. Ruang kosong memberi pemisah hierarki; kartu bukan wadah seragam untuk setiap baris.

### Sintesis A0

| Referensi | Temuan yang dipakai | Batas/lisensi |
|---|---|---|
| Orion Store | Jangkar karakter M3 Expressive, palet eksplisit light/dark/OLED, state skeleton/empty/error yang berbeda, konten adaptif dan state tab terpisah | GPL-3.0; gagasan saja, tidak menyalin kode/aset |
| Android Compose samples / Reply | Pemisahan keputusan navigasi/layout dari feature; compact/medium/expanded, hinge/posture, master-detail, list state dan WindowInsets | Apache-2.0; Reply/wrapper diberi atribusi; tidak menyalin UI |
| Material-3-Design-Kit | Role warna semantic, contoh dynamic vs fallback, tipografi dan daftar komponen standar | Apache-2.0; contoh lebih lama, bukan otoritas API Expressive modern |
| Rhythm | Komponen expressive, spring pada interaksi yang bermakna, pill/rail, posture-aware two-pane, empty/loading dengan teks | GPL-3.0; pola tingkat tinggi saja, tidak menyalin kode/font/aset |
| storytold / ArtCraft | Hirarki alat editorial, panel fungsi semantik, label, status sukses/error yang berbeda | Repo MIT/Apache dengan `NOTICE`, sebagian materi pihak ketiga; tidak menyalin kode/aset/font |
| getartcraft.com | Pengamatan terbatas halaman editorial bernomor dan kelompok alat; mirror menunjukkan hierarki section/media/keterangan | Situs dan asset licensing tidak terverifikasi; mirror tidak resmi/tanpa lisensi; tidak menyalin konten/aset |

**Jangkar:** Orion menjadi inspirasi karakter, tetapi tidak diadopsi visual proprietary/GPL-nya. Compose samples menjadi acuan struktur Compose/adaptif. AndroidX/Material 3 Expressive menjadi otoritas API dan perilaku komponen. Material Design Kit menjadi glosarium role dasar, bukan spesifikasi terbaru. Rhythm dan ArtCraft memperkaya pola interaksi/penyajian tetapi bukan sumber kode StatForge. Hasilnya adalah antarmuka akademik yang tenang, padat secara fungsional, bernapas, bilingual dan menghormati provenance.

## 2. Token visual yang ditetapkan

### 2.1 Tipografi dan angka

- Gunakan `FontFamily.SansSerif` sistem sebagai default: konsisten dengan Android, cakupan glyph Indonesia/Inggris luas, tidak menambah risiko lisensi/font dan mengikuti font scaling OS.
- Peran: `displaySmall` 32sp/40sp untuk judul layar editorial; `headlineSmall` 24sp/32sp untuk judul area; `titleMedium` 18sp/24sp untuk kartu/kelompok; `bodyLarge` 16sp/24sp untuk instruksi; `bodyMedium` 14sp/20sp untuk keterangan; `labelLarge` 14sp/20sp untuk kontrol; `labelSmall` minimal 12sp/16sp hanya untuk metadata sekunder. Hindari label penting yang hanya tampak pada ukuran kecil.
- Tabel dan metrik wajib angka tabular (`fontFeatureSettings = "tnum"`), penjajaran desimal konsisten, dan format locale eksplisit. Kode skrip/teknis memakai monospace hanya saat membantu pemahaman.
- Semua teks mengikuti font scale OS tanpa tinggi tetap yang memangkas isi; uji setidaknya font scale 1.0 dan 2.0 serta Bahasa Indonesia/Inggris.

### 2.2 Warna, profil akademik, Dynamic Color dan AMOLED

Warna status tidak menjadi satu-satunya pembeda: setiap warning/error/sukses juga memiliki label, ikon bermakna atau bentuk yang berbeda. Series grafik memakai palet yang dapat dibedakan, pola garis/marker dan legenda; jangan menyandarkan interpretasi hanya pada warna.

**Fallback akademik terverifikasi secara aritmetika:**

| Peran | Foreground | Background | Rasio kontras |
|---|---|---|---:|
| Teks utama terang | `#17212B` | `#F8F9FA` | 15.46:1 |
| Teks pada surface putih | `#17212B` | `#FFFFFF` | 16.29:1 |
| Teks/ikon tombol utama | `#FFFFFF` | `#164B65` | 9.42:1 |
| Teks utama gelap | `#E3E8EA` | `#101820` | 14.48:1 |
| Teks utama AMOLED | `#F5F7F8` | `#000000` | 19.54:1 |
| Teks tombol utama gelap | `#00354A` | `#A6D1E8` | 8.03:1 |
| Sukses | `#146C43` | `#E7F5EC` | 5.73:1 |
| Peringatan | `#7A4E00` | `#FFF4D6` | 6.57:1 |
| Error | `#A12622` | `#FDECEA` | 6.52:1 |
| Info | `#003F5C` | `#EAF4F8` | 10.07:1 |

Rasio dihitung dengan luminans relatif sRGB WCAG (ambang AA 4.5:1 untuk teks normal; 3:1 untuk teks besar dan komponen grafis non-teks yang relevan). Hasil ini membuktikan hanya pasangan solid pada tabel—bukan seluruh role M3, opacity, overlay, antialiasing, dynamic schemes, screenshot, atau kombinasi warna aplikasi.

- **Academic High Contrast** adalah profil stabil pilihan pengguna yang memakai pasangan fallback dan menyesuaikan semantic colors lewat contrast check.
- **Dynamic Color** dari wallpaper Android 12+ boleh digunakan sebagai preferensi, tetapi bukan jaminan kontras. Peran warna foreground/background harus diuji per pasangan dan fallback akademik diterapkan jika gagal; label data/status tidak boleh hilang akibat perpindahan tema.
- **Dark** memakai neutral gelap. **Pure Black AMOLED** memakai hitam `#000000` untuk bidang permukaan utama dan tetap mempertahankan garis pemisah/tonal card secukupnya agar struktur tabel terlihat. Pilihan ini harus eksplisit, tidak memaksa semua pengguna.
- Token dalam `StatForgeTheme.kt` saat ini hanya mengatur sebagian primary/background/surface; Android 12+ memilih dynamic scheme; argumen `pureBlack` menghitamkan beberapa surface. Profil academic high contrast yang lengkap, UI toggle AMOLED dan pemeriksaan dynamic-pair belum dipenuhi oleh kode saat ini.

### 2.3 Spasi, bentuk, elevasi

- Grid spasi basis 4dp: 4/8dp untuk ikon/label rapat, 12/16dp untuk isi komponen, 24/32dp antarbagian, 40/48dp untuk pemisah area layar. Padding tepi awal 16dp compact dan 24dp medium/expanded, dengan batas lebar konten agar tabel/teks tidak melebar tak terbaca.
- Minimum touch target 48×48dp untuk semua tindakan, termasuk item yang secara visual kecil. Jarak kontrol mempertimbangkan pemakaian satu tangan dan tidak menyatukan aksi berbahaya.
- Bentuk: extra-small 4dp; small 8dp; medium 12dp; large 16dp; extra-large 24dp; expressive 28/32dp atau pill hanya untuk navigasi/aksi yang memang berulang. Grid statistik dan garis tabel tetap tegas; jangan memberi radius besar pada setiap sel.
- Morphing shape untuk perubahan state/progress dan affordance yang punya tujuan; ikon dekoratif tidak menyampaikan status sendiri. Hindari gradien neon umum, glassmorphism, emoji pada kontrol utama, serta kartu seragam.
- Elevasi: data grid 0dp; panel/card related 1dp tonal; floating control 3dp; modal sheet mengikuti elevation/tonal hierarchy resmi. Prioritaskan surface tint/outline dibanding bayangan besar supaya kontras angka tetap bersih.

### 2.4 Motion

- Root theme memakai `MotionScheme.expressive()` dari Material 3 Expressive; sumber AndroidX mendefinisikan kategori `fast/default/slow` spatial dan effects sebagai spring, dengan spatial untuk perubahan bounds/shape dan effects untuk warna/alpha. Gunakan kategori skema itu, bukan duplikasi angka stiffness/damping yang mudah menyimpang dari token resmi.
- Fast spatial/effects: tap, selection, perubahan warna/status kecil; default: transisi panel, reveal sheet dan pergantian mode; slow spatial: perubahan layout besar/hero/kanvas. Pan/zoom kanvas mengikuti gesture langsung, tidak mengejar animasi otomatis.
- Jangan menganimasikan hasil numerik seolah data berubah, jangan menunda kontrol kritis, dan jangan membuat progress palsu. Hormati `Animator duration scale`/pengaturan reduce motion: transisi dipersingkat atau langsung, tanpa kehilangan state/feedback.
- Haptic hanya untuk aksi bermakna yang eksplisit (snap kanvas, profil berubah, hitung selesai) dan tetap opsional; haptic tidak menggantikan visual/semantics.

### 2.5 Komponen dan pola layar

- **HP:** pill navigation berlabel untuk empat workspace; quick action dengan label; sheet untuk pemetaan variabel dan inspector; vertical flow dan toolbar yang tetap reachable.
- **Tablet/DeX/foldable:** NavigationRail + master-detail/split-pane berdasarkan WindowSizeClass/posture/hinge, bukan orientasi saja; panel dapat bertukar/tumpuk jika ruang sempit. Pertahankan state/scroll setiap workspace.
- **Kartu editorial:** judul → temuan/angka kunci → penjelasan singkat → detail yang dapat dibuka; tabel dan sitasi memiliki provenance. Gunakan `tnum` untuk metrik.
- **Chips:** tipe/measure/status/validasi dengan teks serta tindakan apabila tersedia. Jangan menampilkan raw `technical` error sebagai label.
- **Loading/empty/error:** skeleton hanya untuk menunggu pemuatan struktur; `LoadingIndicator` indeterminate untuk kerja tanpa progress riil; progress bernilai hanya dari `EngineJob.poll()`; empty menyebut alasan dan next action; error menyebut pesan lokal dan perbaikan aman. Tidak ada hasil palsu.
- **Insets/back:** edge-to-edge dengan status/navigation bars dan cutout diperhitungkan; Predictive Back tidak boleh kehilangan draft/job state dan harus menampilkan konsekuensi sebelum meninggalkan edit yang belum disimpan.
- **Accessibility:** content descriptions bermakna pada kontrol, ikon dekoratif dikecualikan, urutan fokus/talkback logis, target sentuh ≥48dp, kontras AA, large text tanpa truncation, warna bukan satu-satunya kanal.

## 3. Checklist penerapan (belum dinyatakan lulus)

| Pemeriksaan | Kriteria bukti |
|---|---|
| Fallback palette | Test rasio WCAG untuk setiap pasangan foreground/background yang dipakai, termasuk state disabled/focus/error; tidak hanya angka tabel dokumen |
| Dynamic color | Instrumented/theme tests untuk beberapa wallpaper schemes; audit pasangan aktual, fallback otomatis bila kurang kontras |
| AMOLED | UI preference, seluruh surface utama benar-benar hitam, separation/outline tetap terlihat |
| Typography | `tnum`, string EN/ID, fontScale 1.0/2.0, tidak ada clipping di empat workspace |
| Motion | `MotionScheme.expressive()`, reduce-motion/animator scale, tidak ada progress fiktif, pengujian state transition |
| Navigation/adaptive | 320dp compact, medium, expanded, landscape, posture/fold hinge, DeX window resize; split-pane dan scroll state |
| Accessibility | TalkBack walkthrough, semantics assertions, 48dp bounds seluruh kontrol, contrast snapshot/device test |
| Data/output | grid padat dan chart tidak mengorbankan ketepatan/aksesibilitas untuk dekorasi; angka memakai tabular figures |

## 4. Implementasi dan bukti terkini

`StatForgeTheme.kt` menggunakan `MaterialExpressiveTheme` dan `MotionScheme.expressive()`. Dynamic color Android 12+ tersedia, fallback statis ada, dan parameter `pureBlack` hanya mengubah sebagian surface; belum ada selector yang mencakup seluruh pilihan desain di atas. Pill navigation, rail, profile `ButtonGroup`, `LoadingIndicator`, dan sample `SplitButtonLayout` hadir pada UI. Exact UI run 50283326207 pada code/test SHA `ea4231f` mencatat 97/0/0/0 XML records x86_64 hardware-KVM; real bridge run 50284595145 mencatat 8/0/0/0 test terpilih x86_64 KVM. Ini bukan TalkBack, full contrast, hitbox seluruh kontrol, device ARM64, tablet split-pane, FPS/heap atau release sign-off. Catatan UI yang belum dipenuhi dijabarkan dalam `workspace-blueprints.md` dan `app-traceability.md`.

## 5. Sumber yang dipatok

- [Orion Store](https://github.com/RookieEnough/Orion-Store/tree/2f6ad989af397c4a2e35b23c5997043a2259fe51) — GPL-3.0, tidak menyalin.
- [Android Compose samples](https://github.com/android/compose-samples/tree/924e1b5587f54f1a8b48c39aee0f30c2f503f97d) — Apache-2.0.
- [Material-3-Design-Kit](https://github.com/devrath/Material-3-Design-Kit/tree/4d26a5a84cb594b6f3150e2220e3d0a60c904251) — Apache-2.0.
- [Rhythm](https://github.com/cromaguy/Rhythm/tree/a5d230d5fe7dfb4b056a8158357bed826f0a84ea) — GPL-3.0, tidak menyalin.
- [storytold/artcraft](https://github.com/storytold/artcraft/tree/0fa1ff705541b2f0b7b0e321cee18609b40ddaf7) — MIT/Apache-2.0 dengan `NOTICE`; inspect aset third-party sebelum penggunaan.
- [getartcraft.com](https://getartcraft.com/) — akses live/interaksi dan lisensi situs tidak sepenuhnya terverifikasi; fallback mirror dicatat terpisah di `references/getartcraft.md`.
- [AndroidX Material 3 source](https://github.com/androidx/androidx/tree/188390b7174b88ca07cbaa366de149f05a756c03/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3) — lisensi Apache-2.0; sumber resmi API yang dipakai tema.
