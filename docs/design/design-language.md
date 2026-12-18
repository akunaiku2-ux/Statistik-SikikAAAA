# Bahasa desain StatForge — rancangan awal

Dokumen ini adalah spesifikasi desain; sebagian diterapkan pada UI awal tetapi **belum dibangun atau diaudit pada perangkat**. StatForge memprioritaskan keterbacaan tabel, status perhitungan yang jujur, dan navigasi yang dapat dipakai dengan satu tangan. Identitas visualnya editorial dan akademik, bukan dekorasi yang menyaingi data.

## Sintesis dan atribusi

- [Orion Store](https://github.com/RookieEnough/Orion-Store) (GPL-3.0): arah umum hierarki dan karakter Material 3 Expressive; tidak menyalin kode atau aset.
- [Android Compose samples](https://github.com/android/compose-samples) (Apache-2.0): acuan aplikasi Compose dan adaptasi ukuran layar; Gradle wrapper proyek disalin dari contoh Reply, lihat ADR APP-0001.
- [Material-3-Design-Kit](https://github.com/devrath/Material-3-Design-Kit) (Apache-2.0): inventaris komponen dan warna dinamis; dokumentasi sampelnya bukan bukti API Expressive terbaru.
- [Rhythm](https://github.com/cromaguy/Rhythm) (GPL-3.0): inspirasi hierarki interaksi padat informasi; tidak menyalin kode atau aset.
- [ArtCraft](https://getartcraft.com/) dan [storytold](https://github.com/storytold): inspirasi cara mempresentasikan alat kreatif dengan hierarki editorial. Lisensi situs belum diverifikasi; repo `storytold/artcraft` menyatakan Apache-2.0. Tidak menyalin aset atau kode.

Pengkajian langsung atas struktur UI, tema, motion dan adaptasi setiap sumber masih belum lengkap; jangan menganggap referensi di atas sudah diaudit menyeluruh.

## Token yang direncanakan

- Tipografi: sans-serif bawaan sistem untuk keterbacaan dan cakupan bahasa; headline 28sp/36sp, judul 20sp/28sp, isi 16sp/24sp, label 14sp/20sp. Tabel memakai angka tabular `tnum`; ukuran teks mengikuti skala aksesibilitas.
- Palet dasar: permukaan terang `#F8F9FA`, teks `#17212B`, warna aksi `#164B65` dengan teks putih. Mode hitam: permukaan `#000000`, teks `#E3E8EA`, aksen `#A6D1E8`. Dynamic Color opsional pada perangkat yang mendukung; kontras setiap kombinasi nyata harus diuji ulang.
- Kontras pasangan teks/latar di atas dihitung dengan formula WCAG: 15,46:1, 9,42:1, 17,00:1, dan 12,91:1 (lihat log pengujian; angka harus dikonfirmasi sebelum implementasi). Warna tidak menjadi satu-satunya pembeda status.
- Spasi: kelipatan 4dp; jarak dalam komponen 8/12/16dp; pemisahan bagian 24/32dp; target sentuh minimum 48dp. Bentuk: radius 8dp untuk elemen kecil, 16dp kartu, dan pill untuk navigasi.
- Elevasi: permukaan data 0dp, kartu terkait 1dp tonal, sheet 3dp tonal. Hindari gradien neon dan glassmorphism.
- Motion: gunakan skema spring Expressive resmi ketika API telah diverifikasi; gerakan harus dapat dikurangi sesuai pengaturan sistem. Jangan mengandalkan animasi untuk menyampaikan makna.
- HP: navigasi pill, sheet untuk pemetaan variabel; tablet: rail dan panel berdampingan. Kartu hasil memiliki hierarki judul, ringkasan dan rincian; chip status menyediakan teks, bukan hanya warna.

Rancangan harus divalidasi dengan pengujian kontras, TalkBack, ukuran font besar, perangkat kecil, dan tablet; belum ada klaim kelulusan.

## Penerapan awal dan batasnya

Tema sekarang menggunakan `MaterialExpressiveTheme` dan `MotionScheme.expressive()` berdasarkan sumber AndroidX resmi yang dirujuk ADR APP-0001. Skema warna dinamis dan fallback dasar digunakan; kanvas sketsa lokal menampilkan konstruk serta arah panah dan memiliki undo/redo. Ini **bukan** bukti aksesibilitas, ketepatan M3 artefak, split-pane, animasi atau kesesuaian produk: build dan uji perangkat belum berjalan. `LoadingIndicator` indeterminate dengan label teks dipakai pada inisialisasi engine agar tidak menampilkan progress palsu; suite instrumentasi exact `1e5d224` lulus 94/0/0/0 pada x86_64 hardware-KVM, tanpa anotasi kasus baru secara per-nama. `ButtonGroup` kini dipakai untuk pilihan profil pada form analisis dan menyediakan overflow untuk ruang sempit; exact candidate `d87b3cf` lulus instrumented suite 95/0/0/0 pada x86_64 hardware-KVM. Anotasi tidak mengisolasi tes profil, jadi buktinya suite-level dan bukan usability perangkat fisik. `SplitButtonLayout` kini dipakai pada aksi impor Data untuk menawarkan pilihan sampel cepat melalui menu; aksi impor berkas tetap menjadi leading action, dan ketika sampel sudah dimuat pilihan baru meminta konfirmasi sebelum menggantinya. UI test khusus ditambahkan namun hasil eksekusinya menunggu CI/instrumentasi exact-head; integrasi ini belum dinilai usability atau aksesibilitas perangkat nyata. `FloatingToolbar`, persistensi draft, haptik, grafik, semua ruang kerja dan audit referensi penuh tetap pekerjaan terbuka.

## Status implementasi 2026-12-16

Aplikasi kini memiliki draf lokal sketsa (ADR APP-0002), renderer grafik dan ekspor SVG generik awal, serta daftar teks paginasi untuk nilai grafik. Ini menggantikan pernyataan historis di paragraf sebelumnya bahwa fitur-fitur tersebut belum ada; daftar teks belum diuji dengan TalkBack, dan grafik belum memenuhi seluruh jenis/anotasi, SVG belum diuji melalui SAF perangkat, PNG belum ada. Data Studio memakai jendela baris dan kolom, bukan grid dua dimensi tervirtualisasi penuh. Navigasi telepon kini berupa custom pill berisi empat pilihan workspace dengan tab semantics; tablet masih memakai `NavigationRail`, belum split-pane/WindowSizeClass. Pill/rail belum diverifikasi pada instrumented run setelah perubahan terbaru. Tema fallback hitam saat ini memakai permukaan `#101820`, bukan hitam murni yang direncanakan; token, dynamic color, kontras aktual, motion dan target sentuh masih memerlukan audit implementasi/perangkat.

CI Android berhasil menyelesaikan resolusi artefak dan mencapai lint pada runner jarak jauh setelah compile SDK 37.1 digunakan, dan kemudian tes/lint/assemble standalone lulus pada SHA 4433107; ini bukan bukti pengujian pada perangkat, aksesibilitas atau seluruh penerimaan produk.

## Keputusan adaptasi dan verifikasi palet aktual

Pemeriksaan sumber tambahan diringkas di `references/`: scroll yang dipertahankan per konteks, kepadatan adaptif dan pemisahan warna menurut fungsi adalah gagasan yang digunakan sebagai sasaran, bukan kode yang disalin dari sumber GPL. Pada layar kecil prioritas adalah aksi berlabel dan alur vertikal; pada layar besar sasaran tetap rail dengan split-pane, sementara implementasi kini baru rail. State loading, engine tidak ada, validasi tertunda/gagal, hasil kosong dan format blok tak dikenal harus tetap dapat dipahami tanpa mengandalkan warna saja.

Perhitungan ulang WCAG untuk **fallback yang benar-benar ditetapkan dalam kode**: `#17212B` di `#F8F9FA` 15,46:1; `#FFFFFF` di `#164B65` 9,42:1; `#E3E8EA` di `#101820` 14,48:1; `#00354A` di `#A6D1E8` 8,03:1. Ini hanya empat pasangan warna solid, bukan audit seluruh pasangan Material atau dynamic color, bukan pengujian visual anti-aliasing, dan tidak menggantikan audit TalkBack/font besar.

Spesifikasi alur, state, batas adaptif dan checklist verifikasi ada di `workspace-blueprints.md`; dokumen tersebut membedakan rancangan target dari bukti implementasi saat ini.
