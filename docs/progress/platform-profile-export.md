# PLATFORM: profil kolom dan ekspor tabel

Tanggal audit: 2026-12-18 UTC. Catatan ini khusus untuk increment verifikasi host; bukan Completion Audit dan bukan bukti JNI/Android.

## Perubahan yang sudah digabung

- PR #152 (`e76d548fb1e3c0921ad392d8af29f4cd4fc2b872`) menambahkan probe independen `profile-export-smoke`, checker kontrak, unit test, dan wiring ke `ci-contract.yml` serta job exact-target `core-contract` di `ci-cross-agent.yml`.
- PR #156 (`40ebdbc7d74828d3bee0237847112c34f90674a9`) memperkuat nonmutasi: probe membandingkan metadata dan raw rows sebelum/sesudah seluruh pemanggilan profil/ekspor, termasuk nilai user-missing dan flag-nya.
- Lingkup perubahan hanya `qa/**` dan `.github/workflows/**`; tidak ada implementasi `rust-core/**` atau UI APP yang diubah.

## Bukti yang diperiksa

- Lokal: 19 suite Python QA, 267 tes lulus; validator menerima 12 workflow YAML; `git diff --check` bersih.
- GitHub schema run `50238505213`, job `154945159419`, langkah `Check real column profiles and table exports`: sukses pada head `024c86fd6bf75b1db95413c6d8f40e1c4ac24a73`; annotation menyebut metadata/raw rows lulus, tetapi tetap host-only.
- GitHub PR #152 run `50237820890` dan cross-agent run `50237820840`: langkah profil/ekspor dan exact-target core-contract sukses; checks lain yang berlaku juga hijau.
- GitHub performance job `154945159047` (run `50238505235`), langkah `Report bootstrap benchmark readiness honestly`, sukses pada PR #156. Registry main hanya menandai summary dan OLS sebagai implemented; `sem.pls.bootstrap` tetap planned. Log blob tidak dapat diambil, sehingga isi log tidak diklaim.
- Tes `qa/perf` lokal: 10 tes lulus; pemanggilan readiness checker tanpa file katalog hanya menghasilkan usage error dan bukan benchmark.
- PR #151 di-merge eksternal sebagai `ab4207253084d236a38ebd92cb17ded6099927d3`. PR #153 mencatat bukti JNI recode pada kandidat `fbe21b056b21e74902cb4ca70dc79921d182ee19`, run `50237073621`, lima kasus pada x86_64 KVM. Bukti itu terpisah dari increment host #152/#156 dan tidak diperluas menjadi bukti perangkat fisik atau release.

## Memory master prompt dan audit handoff

- Lampiran CORE tersimpan byte-identik di `docs/progress/core-master-prompt.md`; SHA-256 `48e9ce5685f4dc250273d828ecdfd9af36fdec7ec128d1de531f5b448ff1b42e`.
- Salinan PLATFORM identik pada `docs/progress/platform-master-prompt.md` dan `docs/master-prompts/03-AGEN-3-PLATFORM-ci-bridge-oracle.md`; SHA-256 `4f1b5f614ec75410c84ceb68e2a3c2be1dc113ee18346a0563c144e7bf507bec`.
- Salinan APP identik pada `MASTER-PROMPT-APP.md` dan `docs/master-prompts/02-AGEN-2-APP-android-ui.md`; SHA-256 `c8fc1aa174e7b88b905566d5066519a21c1a15c175f336d35e85f47da6aa69a7`.
- Tidak ada `docs/master-prompts/01...` yang ditambahkan atau prompt PLATFORM/APP yang ditimpa. Salinan CORE yang sudah ada tetap menjadi memori lampiran.
- Semua 19 handoff dibaca untuk audit. Permintaan bentuk profil/ekspor sudah memiliki fixture CORE; increment ini menambahkan bukti host independen, bukan mengklaim seluruh permintaan lintas agen selesai.

## Increment Android fixture PR #163 (kandidat, belum di-merge)

- Branch aktif `arena/74b6ba6f-statistik-sikikaaaa` telah direbase ke `origin/main` `41b6e0c4a63ebca41d397500fe0794888ceb4e41` (PR #165), mempertahankan tes sort dan menambahkan satu tes Android/JNI untuk golden profil/ekspor. Verifier XML kini mewajibkan delapan metode; tes Python helper mengikuti `REQUIRED_METHODS` dan strict count PR #161.
- Validasi lokal pada tree hasil rebase: 19 suite/271 tes Python PASS (termasuk 14 tes E2E verifier), 12 YAML PASS, repository check 668 tracked files PASS, dan `git diff --check` PASS. Expected CSV/HTML/LaTeX tetap dicocokkan secara statis dengan golden fixture; tidak ada bukti lokal Kotlin/JNI.
- Perbaikan count bersifat lokal dan tidak melonggarkan verifier. Raw log CI lama tidak tersedia, sehingga akar CI lama tidak diklaim telah dibaca. Hasil run head sebelumnya `9297eaa` bersifat historis. Gap #22/#87/#158, UI #154, physical ARM64, signing, distribusi, dan Completion Audit tetap terbuka.

## Masih terbuka

- Issue #158 meminta implementasi/benchmark bootstrap 5.000× dari CORE; metode masih planned dan benchmark belum dijalankan.
- Issue #87 tetap terbuka untuk notice/lisensi distribusi, attribution, production signing, dan approval; build/debug bukan approval distribusi.
- PR #149 masih open dengan mergeability `UNKNOWN` pada penyegaran terbaru; tidak di-merge oleh sesi ini. PR #148 (CORE), #99/#139 (APP), dan PR lain di branch eksternal tidak diambil alih.
- Completion Audit dua putaran dan DoD PLATFORM belum selesai; bootstrap, cakupan entrypoint/ARM64/device, lisensi/distribusi, dan status exact-SHA terbaru masih harus diverifikasi.

## Follow-up exact-main reconciliation

- PR #163 is now merged as `d97850948e2be2c8e5a991c05f9050efc2c9d7ad`; its verifier requires eight JNI tests, including `realBridgeProfilesAndExportsGoldenV1Shapes`.
- Main E2E dispatch `50250937484` passed native APK/test APK build, emulator ABI check, emulator execution and strict required-result verifier. No XML count/mode annotation was claimed because its annotation step was skipped; no ARM64 physical conclusion.
- Latest exact-main host oracle `50250886899` and performance `50250934027` also succeeded; profile/export semantics are not counted as statistical oracle method fixtures. Detailed baseline/performance metrics were not available from logs; bootstrap remains unrun.

### Exact-main repeat

- Manual exact-main native E2E `50250937484` passed the eight-required-method verifier on x86_64 emulator after PR #163 was merged. The job did not expose an XML count annotation; do not report a numeric count. This is not physical ARM64.
