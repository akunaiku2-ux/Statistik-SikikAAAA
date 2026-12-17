# Status StatForge

Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.

## CORE

[Progres lengkap](progress/core.md)

- PR #27 merged pada `f000e09`; Guard/ownership/actionlint run `49832144917` succeeded. Bridge baseline SHA `35a65971dcb0a08122dd50dcdc7f4c0e3b968206` lulus `49831871853`, CSV/TSV SHA `3ff4fc1cbdb834242cde7f6d2a3f3c3c8a984b9d` lulus `49836399563`, dan bounded-history/lockfile SHA `c97f98286dbe80bbda3f48ef5adbb3250b4868a3` lulus `49861867454`. Sample catalog/loading/templates lulus pada `49943588652`; profile/export fixture tests dan full CORE host validation terbaru lulus exact-target run `49945190719` pada SHA `397f9bfb052d7c9ab7f4c247b74365e199d5f16c`.
- PLATFORM PR #8 tetap OPEN. Rust run `49838993558` dan native run `49838993693` membuktikan dependency/native gates pada PLATFORM PR tree, bukan exact current CORE source. Lockfile handoff diverifikasi dan diadopsi di `rust-core/Cargo.lock`; exact-current cargo metadata/SPDX/cargo-deny, native ARM64/16 KB/Kotlin/APK, dan JNI/device masih terbuka. Android check `49838994841` gagal generik tanpa diagnosis. Issue #22 tetap OPEN; Issue #28 CORE sample/template implementation dan tests lulus di host run `49945190719`, tetapi APP tidak mengubah DTO/consumption; request/PR reference tetap dilacak terpisah. Issue #29 ditutup.
- Lanjutkan pekerjaan CORE tanpa menunggu PLATFORM: pertahankan C1 terbuka dan teruskan acceptance secara urut. Empat sample A.7.7 kini tertanam; profile/export v1 shapes memiliki fixture/test; lockfile checked-in. Exact-target Cargo metadata/SPDX/cargo-deny, Kotlin/native ARM64 `.so` + ELF 16 KB, JNI/device evidence, Android check yang belum terdiagnosis, dan API A.7.1 lain yang masih kurang harus diselesaikan atau diblokir dengan bukti. Jangan klaim C1/C2/DoD penuh; jangan mengubah area APP/PLATFORM.
- Setelah C1 benar-benar lolos, lanjutkan C2–C7 berurutan, perbarui traceability dan blocker per unit, serta jangan mengubah area milik APP/PLATFORM.

## APP

[Progres lengkap](progress/app.md)

- CORE PR #33 (`066e3b4`) menambahkan empat dataset sintetis dan `quick_templates` opsional versi 1, dengan bukti host CORE run 49945190719; ini belum membuktikan JNI. APP kini membaca ekstensi mentah secara toleran dan hanya menerapkan template yang cocok dengan sample, versi, metode/profil, slot, kolom, batas, dan tipe opsi katalog. Template hanya mengisi form yang dapat ditinjau/diubah; tidak menjalankan analisis, dan validasi engine tetap wajib. Template rusak, tidak dikenal, ambigu atau tidak kompatibel jatuh kembali ke form manual; tidak ada pemetaan variabel ditebak. Tes template dan alur controller/fake lulus (5 tes), tes Compose ditambahkan tetapi belum dijalankan pada perangkat. Label UI memberi tahu pengguna bahwa form diisi untuk ditinjau. Profile/export CORE yang baru dipastikan sesuai envelope yang sudah dipakai APP; integrasi nyata masih menunggu bridge/JNI.
- Run 49945691198 pada `a31996f` lulus unit/lint/debug, release-flow, audit APK dan perakitan APK instrumentasi; emulator masih berjalan saat diperiksa. PR #32 digabung sebagai `60ec887`. Ini tidak menggantikan perintah Gradle lokal atau pengujian perangkat.
- Pemeriksaan langsung setelah integrasi template: 118 tes JUnit lintas modul dan controller/fake dengan stub Android lulus (`kotlinc -jvm-target 17` + JUnitCore); 129 nama resource Inggris/Indonesia cocok dan `git diff --check` lulus. Ini bukan uji Gradle lokal, Compose/device, atau JNI.
- CI run 49947222315 pada `2b632ad` lulus integrasi unit/lint/debug, release-flow, audit APK, dan perakitan APK tes; emulator masih berjalan pada pemeriksaan terakhir. Run 49943958106 pada `f004816` terkonfirmasi gagal sebelum skrip tes: KVM tidak tersedia, emulator timeout saat boot, nol kasus instrumentasi. Ini tidak membuktikan tes UI. Matriks `app-traceability.md` diperbarui tanpa mengklaim completion audit.

## PLATFORM

[Progres lengkap](progress/platform.md)

- Pada PR tree `952ce75` sesudah CORE #33 dan APP #32: bridge `49947315325`, E2E compile `49947315417`, Android `49947315340`, cross-agent `49947315374`, guard `49947315311`, Rust, kontrak, oracle, NIST, performa, dan validasi release semuanya lulus. E2E compile bukan hasil tes perangkat. Generator UniFFI QA adalah workspace terpisah; lock workspace CORE tidak membuktikan resolusi transitive generator sepenuhnya reproducible.
- Pada sandbox, setelah dependensi Python test dipasang sementara, 14 suite `unittest` menghasilkan 86 tes lulus (satu direktori NIST tidak berisi tes unittest), seluruh 11 YAML divalidasi dan actionlint lulus. Percobaan awal test lisensi gagal import karena `license_expression` belum terpasang; run ulang setelah instalasi lulus.
- Generator UniFFI terisolasi kini memiliki `qa/bridge-bindgen/Cargo.lock` tersendiri: direkonstruksi dari tiga annotation transfer run `49948348278`, SHA-256 `1956a945b0e31ff06631438ab81aa6367d5f1b59a1870ff20edcc30f1caab8e8`, TOML berisi 87 paket dan UniFFI 0.33.0. Run tersebut membangun host/bindgen dan menghasilkan library ARM64 tetapi gagal kemudian pada resolusi plugin Gradle Kotlin; penyebab tidak diketahui. CI dan Gradle kini memakai `--locked` untuk generator; validasi Actions pada commit baru diperlukan. Lockfile mengunci resolusi Cargo, bukan seluruh toolchain, dependency Gradle, provenance, atau kepatuhan distribusi.
- Bridge CI `49948797804` pada `8c8c94d` lulus menggunakan lock CORE yang di-check-in **dan** lock generator `qa/bridge-bindgen` dengan `--locked`: host/bindgen, ARM64, JVM, audit APK native dan POM. Ini bukan bukti JNI, seluruh toolchain deterministik atau persetujuan distribusi. Main APP #34 (`79ea40d`) digabung dalam `27ffb88`; CI perlu diperiksa terhadap tree gabungan.

## Katalog

Katalog mesin aktual tidak tersedia.

## Oracle

Laporan pembanding mesin aktual tidak tersedia.

## Issue terbuka

- for:core: 2 (maksimum 100 issue terbaru diperiksa)
  - [\[APP→CORE\] Optional sample quick-template role mappings](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/28)
  - [\[CORE\] Expose tested UniFFI ABI for Android native bridge](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/22)
- for:app: 0 (maksimum 100 issue terbaru diperiksa)
- for:platform: 1 (maksimum 100 issue terbaru diperiksa)
  - [\[PLATFORM\] Jalankan Android CI pada branch APP dan sediakan workflow dispatch](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/12)
