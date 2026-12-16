# Rhythm

Sumber: https://github.com/cromaguy/Rhythm, commit `a5d230d5fe7dfb4b056a8158357bed826f0a84ea`; GPL-3.0. Konfigurasi Gradle dan sebagian `PlayerScreen.kt` serta `theme/Theme.kt` diperiksa; contoh mengelola tampilan pemutar dan pilihan tema. Gagasan: hirarki konten padat dengan kontrol tema, bukan meniru tampilan pemutar secara literal. Tidak ada kode/aset disalin; motion dan semua keadaan layar belum diaudit.

Pemeriksaan tambahan `theme/Shape.kt` menunjukkan skala sudut membulat yang bertingkat. Hanya ide skala bentuk yang dirujuk; tidak menyalin kode.

Telaah tambahan `AdaptiveTwoPaneLayout.kt` dan `ExpressiveNavigation.kt` pada commit yang sama: pemilihan susunan dipengaruhi lebar/orientasi/postur, sementara navigasi menyesuaikan bentuk dan insets. Ini mendukung kebutuhan uji foldable dan split-pane, bukan bukti implementasi StatForge. Hanya gagasan umum yang dicatat; kode GPL tidak disalin.

Telaah `RhythmLoadingIndicator.kt` menemukan penggunaan Material 3 `LoadingIndicator` dengan warna semantik; `ExpressiveCookieEmptyState.kt` menggabungkan judul/teks penjelas dan ikon dekoratif yang tidak memiliki deskripsi aksesibilitas tersendiri. Keputusan StatForge: state kosong/loading harus punya teks bermakna, ikon dekoratif tidak menggantikan label, dan indikator indeterminate tidak boleh mengklaim persentase. Ini gagasan desain, bukan kode atau aset yang disalin dari GPL.
