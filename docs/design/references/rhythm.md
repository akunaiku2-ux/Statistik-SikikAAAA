# Rhythm — telaah A0

- **Sumber:** [cromaguy/Rhythm](https://github.com/cromaguy/Rhythm), commit `a5d230d5fe7dfb4b056a8158357bed826f0a84ea`; README dan kode menyatakan GPL-3.0/GPL-3.0-or-later.
- **Dibaca:** README; `app/src/main/java/chromahub/rhythm/app/shared/presentation/{screens/player/ExpressivePlayerScreen.kt,components/bottomsheets/AdaptiveTwoPaneLayout.kt,components/common/ExpressiveNavigation.kt,components/common/ExpressiveCookieEmptyState.kt,components/common/RhythmLoadingIndicator.kt,theme/Theme.kt,theme/Shape.kt}`.

## Temuan per aspek

- **README/struktur:** aplikasi Android audio dengan Material 3 Expressive, dynamic theming, tablet dan foldable, navigasi konten media dan status playback. Ini sumber berorientasi interaksi/media padat, bukan model analisis/statistik.
- **Tema, palet, tipografi, bentuk:** `Theme.kt` membangun light/dark dan beberapa preset/dynamic theme; `Shape.kt` memberi skala radius dan token bentuk spesifik. Komposisi tema mengandung typography Material. Prinsip yang diambil: semantic surface roles, bentuk memiliki fungsi, kontrol/lembar punya radius terbedakan. Tidak menyalin palet/font.
- **Komponen, motion dan navigasi:** `ExpressiveNavigation.kt` menggabungkan pill indicator, label, NavigationBar/Rail, insets dan spring animasi selected/pressed. `ExpressivePlayerScreen.kt` menggunakan spring dan bottom-sheet untuk kontrol sekunder. Ini inspirasi gerak terarah, bukan alasan menganimasi angka/hasil.
- **Adaptif:** `AdaptiveTwoPaneLayout.kt` memisahkan master/detail secara side-by-side pada tablet landscape atau posture book/separated dan menumpuk pada ponsel/portrait. Algoritma ini contoh implementasi spesifik; StatForge tetap harus menggunakan window/posture APIs dan menguji hinge, DeX serta perubahan ukuran.
- **Empty/loading/accessibility:** `ExpressiveCookieEmptyState.kt` memberi judul dan teks pendamping; ilustrasi ikon diberi `contentDescription=null` (dekoratif). `RhythmLoadingIndicator.kt` membungkus Material `LoadingIndicator`, bukan progress bernilai palsu. StatForge mengadopsi teks status eksplisit dan ikon dekoratif yang tidak menggantikan label; kontras/semantics tetap perlu diuji sendiri.

## Lisensi dan batas

Repositori GPL-3.0. **Tidak menyalin source, gambar, font, ikon, kode shape, atau aset** ke APK; catatan ini hanya merujuk pola yang diamati. Tidak semua fitur, state dan tes Rhythm diaudit; tidak ada bukti bahwa pola tersebut lulus pada perangkat StatForge.
