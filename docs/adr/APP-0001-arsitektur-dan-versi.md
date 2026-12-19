# APP-0001 — arsitektur, versi toolchain, dan baseline desain

- **Tanggal keputusan awal:** 2026-12-16
- **Audit A0 diperbarui:** 2026-12-16
- **Status:** keputusan versi/build didukung konfigurasi sumber dan hosted CI; live website getartcraft.com dan audit perangkat/rilis memiliki batas yang dinyatakan.

## Konteks dan keputusan

StatForge memakai proyek modular Compose dan kontrak Kotlin `EngineGateway`. `engine-bridge` disertakan hanya saat direktori tersedia; aplikasi tanpa bridge menampilkan status jujur, bukan data statistik palsu. Semua panggilan gateway sinkron dijalankan pada dispatcher background. JSON baru/field tak dikenal harus diabaikan dengan aman sesuai kontrak.

### Versi dan bukti pemilihan

Sumber pembanding dipatok pada [Android Compose Samples / Reply commit `924e1b5587f54f1a8b48c39aee0f30c2f503f97d`](https://github.com/android/compose-samples/tree/924e1b5587f54f1a8b48c39aee0f30c2f503f97d). File `Reply/gradle/libs.versions.toml` mendeklarasikan:

| Komponen | Versi | Keputusan APP |
|---|---:|---|
| Android Gradle Plugin | 9.5.3 | Dipakai untuk application/library |
| Kotlin + Compose compiler plugin | 2.5.0 | Dipakai untuk Kotlin Android, Compose dan serialization |
| Compose BOM | 2026.12.00 | Dipakai konsisten di seluruh modul Compose |
| Kotlin serialization JSON | 1.13.0 | Dipakai pada `engine-api` |
| Coroutines | 1.11.0 | Dipakai pada gateway/controller/test |
| minSdk | 26 | Ketentuan Charter |
| compileSdk | 37 API level 1 | Mengatasi kebutuhan metadata Compose 1.13.1 yang diverifikasi runner |
| targetSdk | 37 | Properti proyek; penerimaan target/perangkat dan kebijakan distribusi tetap perlu review release |
| Gradle wrapper | 9.6.0 | Wrapper proyek diverifikasi oleh build hosted; awalnya diambil dari sample Reply dengan atribusi Apache-2.0 |

Versi di atas tidak dipilih dari tebakan. Maven/Google repositories tersedia pada runner: hosted build `testDebugUnitTest`, `lintDebug`, `assembleDebug`, Android integration dan release-flow berhasil pada exact candidates sebelumnya (mis. run 50283326207 untuk `ea4231f`, 50286644397 untuk merge/branch candidate `08225bd`). Source APP tidak berubah pada sinkronisasi docs-only setelah candidate tersebut; pemeriksaan merge-head baru harus dilihat tersendiri. Ini adalah bukti resolution/build konfigurasi CI, bukan jaminan semua versi selalu terbaru, rilis produksi, atau dukungan seluruh perangkat.

Pada sandbox sesi ini, akses langsung ke `dl.google.com`, `services.gradle.org` dan `repo.maven.apache.org` sebelumnya gagal TLS dan JDK/SDK lokal tidak tersedia. Alternatif yang telah dipakai: source/version manifest GitHub yang dipatok dan hosted GitHub Actions. Jadi resolusi dependency telah terbukti di CI walau tidak dapat diulang dari sandbox lokal.

## Material 3 Expressive API dan sumber

Sumber AndroidX resmi [commit `188390b7174b88ca07cbaa366de149f05a756c03`](https://github.com/androidx/androidx/tree/188390b7174b88ca07cbaa366de149f05a756c03/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3) diperiksa untuk `MaterialExpressiveTheme`, `MotionScheme.expressive()`, `LoadingIndicator`, `SplitButtonLayout`, `ButtonGroup` dan `HorizontalFloatingToolbar`. `MotionScheme.kt` membedakan spatial spring (ukuran/bentuk) dan effects spring (warna/alpha). API sumber diverifikasi pada commit; kompatibilitas compile dari artefak yang proyek gunakan dibuktikan oleh hosted Android/compile checks untuk komponen yang benar-benar digunakan, bukan otomatis seluruh API Expressive yang disebut prompt.

## Kajian referensi A0 dan lisensi

Kajian/jejak source-by-source disimpan pada `docs/design/references/` dan sintesis/tokens di `docs/design/design-language.md`. Orion Store dan Rhythm berlisensi GPL-3.0, maka tidak ada source/asetnya disalin. Compose Samples dan Material-3-Design-Kit berlisensi Apache-2.0; hanya pola yang dirujuk, kecuali Gradle wrapper Reply dengan atribusi. `storytold/artcraft` menyatakan MIT/Apache serta membawa `NOTICE`; tidak ada kode, font, UI asset atau konten yang dipakai. Lisensi getartcraft.com dan mirror GitHub pihak ketiga tidak terbukti; tidak ada aset/teks yang disalin. Live interactive site tidak dapat diperiksa ulang dari jaringan yang tersedia; fallback repository resmi produk dan mirror statis telah diperiksa dan limitation-nya dicatat.

## Arsitektur modul dan ABI

Modul APP: `engine-api`, `core-common`, `core-designsystem`, `feature-data-studio`, `feature-analyze`, `feature-canvas`, `feature-output`, `app`; `:engine-bridge` milik PLATFORM tetap kondisional. Paket lama dipertahankan ketika modul dipisah untuk menghindari pemecahan kontrak; build/ownership checks mengawasi perubahan.

`minSdk=26`; release ABI arm64-v8a. Debug dapat multi-ABI untuk hosted emulator; opsi `statforge.arm64Only` mengatur APK kandidat. Ini tidak membuktikan perangkat ARM64 fisik atau alignment 16 KB; tugas tersebut tetap perlu hasil gate PLATFORM/real-device.

## Konsekuensi dan batas

- Pilihan toolchain dan API sumber kini dipatok dan hosted-resolved; jangan mengubah versi tanpa memeriksa sumber resmi dan menjalankan ulang build.
- A0 dokumentasi desain tersedia dengan keterbatasan getartcraft yang transparan. Nilai token akademik ditetapkan di design-language tetapi belum semuanya diterapkan; contrast table hanya bukti aritmetika pasangan solid.
- Dynamic Color, Pure Black AMOLED, accessibility/font scale, split-pane, Motion/reduce-motion, 16 KB alignment, lisensi semua dependency rilis dan signing/distribution perlu verifikasi terpisah. Hosted build hijau bukan release approval.
