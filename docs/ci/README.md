# CI StatForge

Semua hasil harus dibaca untuk SHA yang benar. Job yang melewati build karena
komponen belum ada **bukan** bukti build lulus. Lihat `docs/progress/platform.md`
dan `docs/blockers/platform.md` untuk bukti dan keterbatasan terkini.

- **Guard** (`ci-guard.yml`): validasi YAML/invarian pemicu, actionlint,
  tes ownership/ELF/diagnostik, pemindaian ukuran/kredensial, dan job kualitas
  repo. Pemeriksaan kualitas fail-closed untuk nama/path terlarang di seluruh
  indeks, emoji dan marker `TODO:`/`FIXME:` tanpa referensi issue pada berkas
  yang berubah, Conventional Commit PR title, serta trailer `Agent:` pada HEAD
  PR commit. Pada berkas berubah, typos memeriksa sumber/kode dan konfigurasi,
  editorconfig-checker memeriksa berkas teks, markdownlint-cli2 memeriksa
  Markdown, dan lychee memeriksa tautan di Markdown yang berubah. Lint Markdown
  mempertahankan pemeriksaan isi, tautan, dan aturan struktural; aturan panjang
  baris serta format heading/list/fence/table historis dikecualikan agar prompt
  dan traceability yang dibekukan tidak perlu diubah. Berkas Bahasa Indonesia
  tidak masuk kamus bahasa Inggris typos; kode dan konfigurasi tetap diperiksa.
  Versi npm dikunci di `qa/repository-quality/package-lock.json`, versi Go
  editorconfig-checker dipatok ke `v4.1.0`, dan action lychee dipatok ke SHA. Job PR mengambil peta dan skrip kepemilikan dari base;
  definisi workflow PR masih dapat diubah, sehingga bukan batas keamanan penuh
  tanpa ruleset tepercaya.
- **Rust** (`ci-rust.yml`): jika workspace ada, toolchain stable, cache
  `Swatinem/rust-cache@v2`, fmt, clippy, test, NIST, pemeriksa metadata SPDX dan
  `cargo-deny`; hasil langkah independen tetap dilaporkan meski fmt gagal.
  Audit metadata bukan audit lisensi Gradle, APK atau penasihat hukum.
- **Android** (`ci-android.yml`): jika wrapper/settings ada, JDK Temurin 21,
  cache `gradle/actions/setup-gradle@v5`, testDebugUnitTest, lintDebug dan
  assembleDebug. Bila tidak ada, dinyatakan tidak dijalankan. Bridge native
  belum siap dan tidak otomatis dibuktikan oleh build standalone.
- **Kontrak** (`ci-contract.yml`): tes skema/contoh dan, jika `stat-ffi` ada,
  probe Rust memanggil katalog mesin nyata lalu memeriksa skema dan ID A.8.
  API yang belum tersedia tidak dianggap lulus.
- **Oracle R** (`ci-oracle.yml`): full R/Rust differential harness untuk push
  main yang relevan, jadwal mingguan (`37 6 * * 1`), dan dispatch manual. PR
  memakai `ci-oracle-pr.yml`: tes drift/comparator Python serta tepat
  `ols_01.json`, `summary_01.json`, dan `explore_01.json` ketika catalog nyata
  menandai explore sebagai implemented melalui engine probe. Coverage PR gagal
  bila catalog memiliki metode implemented di luar subset atau laporan melebihi
  subset. Full harness, fixture lain, NIST, dan edge cases pada workflow PR
  adalah **NOT RUN**; planned bukan pass numerik. Explore yang masih planned
  dilewati secara eksplisit oleh comparator, bukan dianggap lulus numerik. Ini pengujian host, bukan JNI
  atau validasi seluruh metode planned. `ci-cross-agent.yml` juga memiliki
  dispatch CORE untuk target SHA terpisah. Lihat `qa/engine-probe/README.md`.
- **Lisensi dokumen** (`ci-license-docs.yml`): push/PR untuk
  `docs/licenses/**` dan policy/test terkait menjalankan tes Python dokumen,
  renderer, dan policy dengan evidence sintetis. Ini bukan resolusi dependensi,
  rekonsiliasi arsip Cargo, audit APK, signing, atau approval distribusi.
- **Performa** (`ci-performance.yml`): probe release memproses 100.000 × 30 dan mengukur pembatalan; median tiga sampel kandidat/base dibandingkan pada runner yang sama dan hasil disimpan sebagai artefak. Tanpa baseline, perbandingan tidak dijalankan; bootstrap 5.000× belum tersedia. Regresi >25% pada push main dilaporkan oleh job terpisah yang tidak menjalankan kode kandidat. Lihat `qa/perf/README.md`.
- **NIST** (`ci-nist.yml`): memeriksa observasi, koefisien dan standard error
  Longley terhadap sumber primer; koneksi ke situs NIST adalah ketergantungan
  eksternal. Dataset Norris/NoInt1 juga digunakan oleh tes Rust terpisah.
- **Native E2E** (`ci-e2e.yml`): push main relevan, jadwal mingguan atau dispatch;
  gagal jelas bila bridge atau KVM belum tersedia. Tes menggunakan gateway nyata,
  bukan fake; hasil emulator hanya diklaim untuk run exact-SHA yang berhasil,
  bukan untuk perangkat fisik ARM64 atau cakupan seluruh API. Lihat `qa/e2e/README.md`.
- **Rilis** (`release.yml`): tes alur release pada PR menggunakan tool uji;
  kandidat arm64 hanya pada push dan melewati audit metadata POM, ABI, ELF,
  ZIP alignment dan signature. `ci-bridge.yml` dan `release.yml` tidak lagi
  menyertakan `docs/licenses/**` dalam allowlist push/PR. Perubahan campuran
  kode+lisensi tetap memicu workflow berat melalui path kode dan checkout tetap
  memuat dokumen lisensi. Perubahan **hanya dokumen lisensi** menjalankan
  workflow ringan di atas; native/release job, kandidat, signing, dan full
  license/release audit adalah **NOT RUN**, bukan lulus. Dispatch manual
  `ci-bridge.yml` tetap dapat menjalankan audit native/lisensi penuh. Kualitas
  mesin, kontrak, E2E dan audit distribusi harus diperiksa terpisah; workflow
  kandidat tidak menegakkan semuanya. Lihat `docs/release/README.md`.
- **Uji lintas-agen** (`ci-cross-agent.yml`): `workflow_dispatch` menerima
  target `app`/`core` dan SHA penuh; satu job `validate-target` memverifikasi
  SHA melalui GitHub API sebelum checkout kandidat. SHA yang tidak tersedia
  membuat job kandidat skip dengan galat yang jelas; token hanya dipakai pada
  step preflight. Kandidat di-checkout detached tanpa kredensial, build hanya
  izin baca. Pada PR, kandidat adalah SHA base yang
  tercatat pada event, bukan commit lama yang di-hardcode; dispatch menguji
  SHA penuh yang diberikan. Tidak ada penerbitan check tambahan ke SHA base.
  APK debug standalone yang diunggah berlabel belum diverifikasi, bukan rilis;
  job audit terpisah memeriksa ABI/native ELF, ZIP alignment dan signature. `instrumentation=true` secara eksplisit mengaktifkan emulator x86_64; job ini tidak membuktikan JNI bila bridge belum ada. Tanpa akses KVM job gagal segera sesudah kompilasi APK tes dan melaporkan bahwa tes perangkat tidak berjalan. Untuk diagnostik saja, `software_emulation=true` mengizinkan fallback software yang dapat sangat lambat dan habis waktu; tidak mengubah gate bukti. Contoh run `50054269986` menghabiskan 20 menit pada boot software tanpa berhasil.

Push dan PR dibatasi ke main. Oracle full dan quick-PR memakai trigger event
yang saling terpisah; dokumen lisensi memakai workflow ringan yang terpisah dari
allowlist workflow berat. Perubahan campuran tetap dapat memicu beberapa
pemeriksaan yang memang relevan. Concurrency dan timeout tetap wajib. Cache
hanya dipasang ketika teknologi dipakai; Go
untuk instalasi actionlint tidak menggunakan cache. Artefak dan log diagnostik
berumur pendek. `workflow_dispatch` telah berhasil terhadap branch PLATFORM di
sesi ini, tetapi ketersediaan workflow/izin GitHub bisa berubah; jangan
menganggap workflow sudah berada di default branch sebelum PR digabung.

### Snapshot status dari CI oracle

Job oracle mengunggah `engine-status.md` jika katalog dan laporan cakupan tersedia, dengan SHA run yang diberikan CI. Katalog dan laporan diperiksa konsistensinya; angka `pass` pada laporan baru dihitung per **metode**, bukan jumlah fixture. `planned` bukan kelulusan numerik. Snapshot PR menggunakan tree yang diperiksa workflow (dapat berupa merge commit), bukan otomatis main terbaru; asal/sha tetap perlu diverifikasi. Issue tidak diambil di job ini. Tanpa masukan, generator status lokal tetap menyatakan data tidak tersedia.

### Diagnostik native E2E

Dispatch `Native Android end-to-end` dapat mengaktifkan `allow_temporary_lock`
untuk mencoba E2E meski lock CORE belum diadopsi. Ini menghasilkan lockfile
sementara di runner, mencatat SHA-256, dan **bukan** bukti reproducibility atau
persetujuan rilis. Jadwal dan push tidak membuat lockfile sementara. Workflow
mengompilasi APK dan test APK sebelum memeriksa KVM, lalu hanya menyatakan lulus
jika XML menunjukkan tepat satu hasil sukses dari smoke test native yang dituju;
hasil hilang, gagal, dilewati atau duplikat ditolak.

Untuk kandidat APP yang memiliki bridge dan lockfile, dispatch cross-agent dapat
memilih `instrumentation=true` dan `native_smoke=true`. Ini hanya menjalankan
tes JNI independen PLATFORM di proses APK kandidat; workflow memeriksa engine
x86_64 pada APK dan mewajibkan tepat satu hasil JUnit smoke yang sukses. Mode
ini tidak menjalankan suite UI APP dan tidak mengklaim approval rilis. KVM tetap
diperlukan secara default; fallback software hanya opt-in diagnostik. Bila
emulator gagal boot atau hasil tes tidak ada, bukti JNI tidak ada.

### Menjalankan ulang oracle R secara manual

Gunakan `gh workflow run ci-oracle.yml --ref main` untuk regenerasi fixture R dan membandingkan facade pada tree main yang ditunjuk saat dispatch. Full oracle juga berjalan pada jadwal mingguan; PR memakai quick subset otomatis dan tidak menggantikan run full. Pemicu manual memiliki grup concurrency berbeda dari push/schedule sehingga tidak membatalkan pemeriksaan otomatis; tulis SHA dan URL run dalam catatan. Job pembuat issue otomatis tetap hanya berjalan pada kegagalan push main, sehingga hasil dispatch/schedule perlu dilaporkan secara eksplisit. Planned bukan pass numerik.

Native E2E `ci-e2e.yml` tetap fail-closed pada KVM untuk push dan jadwal.
Dispatch manual dapat memilih `software_emulation=true` sebagai fallback
**diagnostik** jika KVM tidak tersedia; mode ini lambat dan dapat timeout.
Hanya hasil XML smoke yang benar-benar lulus membuktikan eksekusi, bukan boot,
kompilasi atau pilihan fallback saja. Run manual terpisah concurrency dari push.
