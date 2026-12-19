# Material 3 Design Kit — telaah A0

- **Sumber:** [devrath/Material-3-Design-Kit](https://github.com/devrath/Material-3-Design-Kit), commit `4d26a5a84cb594b6f3150e2220e3d0a60c904251`; lisensi repository Apache-2.0 diverifikasi dari metadata GitHub.
- **Dibaca:** README dan daftar modul komponen; `Application/app/src/main/java/com/istudio/materialapp/ui/theme/{Theme,Type}.kt`; `ui_navigationdrawer/NavigationContent.kt`; `ui_bottomnavbar/activity/BottomNavigationBarActivity.kt`; tree komponen shape, bottom sheet, buttons dan toolbar.

## Temuan per aspek

- **README/komponen:** katalog contoh Material 3 Compose yang menguraikan role warna (primary/on-primary, container, surface, error, inverse), komponen buttons, TextField, selection, tab row, toolbar, bottom navigation, bottom sheet, dropdown, dialog dan navigation drawer. Ini berguna sebagai indeks komponen, bukan standar visual mutakhir.
- **Tema/warna:** `Theme.kt` memakai `lightColorScheme`/`darkColorScheme` dan dynamicColor Android 12+ dengan fallback statis; pilihan dynamic color dapat dimatikan. Implementasi menunjukkan bahwa dynamic color adalah pilihan, bukan syarat tunggal brand.
- **Tipografi/bentuk:** `Type.kt` mengatur bodyLarge 16sp/24sp dan font sistem; file tema memiliki skema warna yang dibangkitkan. Sampel shape dan elevation yang tersedia merupakan material pengantar; tidak ada spesifikasi shape morphing Expressive modern yang dapat dipakai StatForge.
- **Navigasi dan komponen:** `NavigationContent.kt` menampilkan modal drawer dengan label, selected state dan contentDescription ikon; aktivitas bottom navigation memperlihatkan komposisi Surface/Scaffold. Ini contoh edukatif komponen, bukan adaptasi `WindowSizeClass` untuk foldable.
- **Motion, empty/loading, adaptasi:** pada README/file terpilih tidak ditemukan satu sistem motion spring, katalog loading/empty state, atau pola dual-pane berbasis postur. Kekosongan ini dicatat; tidak diasumsikan sebagai kemampuan repo.

## Keputusan StatForge dan lisensi

Adopsi hanya pemisahan role warna, penggantian dynamic color dengan fallback yang dapat diuji, dan penggunaan komponen standar sesuai semantik. API Expressive diverifikasi terpisah dari sumber AndroidX resmi, bukan dari repo contoh yang usianya lebih lama. Tidak menyalin kode atau aset; tidak menganggap dokumentasi repo ini sebagai pengganti WCAG atau audit AndroidX.
