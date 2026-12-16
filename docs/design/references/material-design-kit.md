# Material 3 Design Kit

Sumber: https://github.com/devrath/Material-3-Design-Kit, commit `4d26a5a84cb594b6f3150e2220e3d0a60c904251`; Apache-2.0. README, struktur komponen dan sebagian `Theme.kt` diperiksa: sampel membedakan skema terang/gelap dan dynamic color. Gagasan: gunakan warna semantik dan pilihan skema yang bisa dibaca. Versinya lama dan bukan acuan verifikasi API Expressive modern; tidak ada kode/aset yang disalin.

Pemeriksaan tambahan `ui/theme/Type.kt` menunjukkan contoh gaya body/title/label. Pemilihan tipografi StatForge tetap spesifikasi sendiri; sampel tidak membuktikan API Expressive terbaru.

Telaah tambahan contoh `BottomNavigationBarActivity.kt` menunjukkan tema dan surface diletakkan di sekitar konten navigasi; ini contoh struktur komponen dasar yang lebih lama, bukan bukti perilaku adaptive terbaru. Tidak ada kode disalin.

Telaah `ui_navigationdrawer/NavigationContent.kt` memperlihatkan item navigasi berlabel, ikon dan state terpilih. Ini hanya ilustrasi struktur navigasi M3; StatForge mempertahankan bar/rail adaptifnya sendiri dan masih perlu audit TalkBack serta split-pane. Tidak ada kode/aset disalin.
