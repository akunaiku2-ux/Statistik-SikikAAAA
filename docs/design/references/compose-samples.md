# Android Compose samples

Sumber: https://github.com/android/compose-samples, commit `924e1b5587f54f1a8b48c39aee0f30c2f503f97d`; Apache-2.0. README, konfigurasi Reply dan sebagian `ReplyApp.kt` diperiksa. Contoh memilih tipe navigasi dan satu/dua panel sesuai ukuran jendela/postur; ini menginformasikan rencana adaptif. Gradle wrapper disalin dari Reply, atribusi dan status versi di ADR APP-0001. Belum diuji pada perangkat atau diaudit menyeluruh.

Pemeriksaan tambahan `Reply/ui/theme/Theme.kt` menemukan cabang warna dinamis Android 12+ dan tipografi tema. Ini pola adaptasi saja; belum menjadi uji atas StatForge.

Telaah `Jetcaster/mobile/.../ui/shared/Loading.kt` menunjukkan state loading terpusat dengan `CircularProgressIndicator`. Keputusan StatForge: gunakan indikator indeterminate jika engine belum memberi progress nyata, dan indikator bernilai hanya untuk angka `poll()`. Sampel ini bukan uji aksesibilitas atau performa APP; tidak ada kode loading yang disalin.
