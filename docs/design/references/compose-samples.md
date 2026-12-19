# Android Compose samples — telaah A0

- **Sumber primer:** [android/compose-samples](https://github.com/android/compose-samples), snapshot README dan Reply pada commit `924e1b5587f54f1a8b48c39aee0f30c2f503f97d` (Apache-2.0; lisensi repo diverifikasi lewat GitHub API).
- **Dibaca:** README, `Reply/app/src/main/java/com/example/reply/ui/ReplyApp.kt`, `ReplyListContent.kt`, `navigation/ReplyNavigationComponents.kt`, `ui/theme/{Theme,Type,Shapes,Color}.kt`, dan `Reply/gradle/libs.versions.toml`. Pinned source file URLs mengikuti commit di atas.

## Temuan per aspek

- **Arsitektur/README:** repository adalah kumpulan project contoh independen, dari arsitektur nyata JetNews sampai Reply yang khusus adaptif. README mengarahkan pembaca ke variasi layout, theming, animasi, teks, dan layar besar; tidak diasumsikan semua sample memiliki kualitas/fitur yang sama.
- **Navigasi dan layout:** Reply memilih NavigationBar, NavigationRail atau permanent drawer dari ukuran jendela/postur. `ReplyApp.kt` membuat single-pane untuk compact; medium menjadi dual-pane bila fold memisahkan; expanded menjadi dual-pane. `ReplyNavigationComponents.kt` memperhitungkan posture, ukuran jendela dan posisi konten navigasi. `ReplyListContent.kt` memakai master-detail dua panel, `LazyListState`, dan insets sistem. Ini acuan utama StatForge untuk adaptasi; bukan pola yang disalin verbatim.
- **Tema, warna, tipografi, bentuk:** `Theme.kt` menyediakan dynamic light/dark pada Android 12+ dan fallback skema, lalu memasang typography. `Type.kt`, `Shapes.kt`, dan `Color.kt` memisahkan token concern. `Shapes.kt` menggunakan bentuk Material yang konsisten; StatForge tetap memakai sistem token miliknya.
- **Komponen, motion, state kosong/loading:** Reply menggunakan Material components dan komposisi state UI; rute yang belum dibuat mengarah ke `EmptyComingSoon`. Repo README menunjuk sample animasi di aplikasi lain (Jetsnack/Jetcaster/Jetchat), sehingga Reply sendiri bukan sumber spesifikasi motion tunggal. Loading dan state kosong tidak distandarkan lintas semua sample; jangan mengklaim satu pola universal.
- **Praktik yang diadopsi:** batas lebar/postur dan status navigasi dipisahkan dari fitur; state daftar dipertahankan; isi tetap dapat dibaca tanpa animasi. StatForge mengadaptasi prinsipnya ke navigasi empat workspace dan pasangan grid/inspector.

## Lisensi dan batas

Apache-2.0 diverifikasi dari GitHub API di snapshot repo. Gradle wrapper proyek APP berasal dari Reply dan atribusinya tercatat di APP-0001; tidak ada source UI, layout, ikon, font atau aset lain yang disalin. Telaah ini mencakup sample terpilih, bukan semua kode/test dalam seluruh repository atau uji perangkat StatForge.
