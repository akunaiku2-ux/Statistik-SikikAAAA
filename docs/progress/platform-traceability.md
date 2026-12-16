# Jejak persyaratan PLATFORM (awal; audit penyelesaian belum dilakukan)

| Kelompok | Implementasi/bukti | Status |
|---|---|---|
| Simpan prompt dan Charter | `platform-master-prompt.md`, `docs/CHARTER.md` | Disalin; cek byte di sesi ini |
| P0 audit | `platform.md`, ADR PLATFORM-0001 | Awal |
| B.2 CI, cache, rilis | `ci-guard.yml`; validasi YAML lokal | Parsial; workflow Rust, Android dan rilis bersyarat tersedia; build Android/rilis nyata dan cargo-deny menunggu verifikasi |
| B.3 kepemilikan | `.github/ownership.yml`, `scripts/check_ownership.py`, `qa/guard/` | Parsial; 9 tes unit/integrasi termasuk status; pemindai sederhana; belum PR uji atau kebijakan tepercaya dan penegakan tepercaya |
| B.4 bridge/ELF | `scripts/verify_elf_alignment.*`, `scripts/check_bridge_readiness.py`, `qa/bridge/` | Parsial; ELF dan APK positif/negatif diuji, prasyarat bridge diperiksa; bridge belum ada |
| B.5 oracle R/harness | `tools/oracle_r/`, `qa/oracle-harness/`, `ci-oracle.yml` | Parsial: 108 fixture dari 9 metode diuji di webR dan CI R Linux, termasuk kecocokan snapshot; pembanding Python diuji, probe Rust memanggil mesin: 12 fixture OLS pada CORE 8c12cfe cocok untuk empat nilai, tetapi seluruhnya partial karena dua SE tidak ada; cakupan belum lengkap |
| B.6 schema, E2E, performa, lisensi | `contracts/v1/`, `qa/contract-tests/`, `ci-contract.yml` | Parsial: 8 skema, pemeriksa katalog, metadata lisensi dan konfigurasi cargo-deny tersedia; katalog CORE nyata SHA 8bae70a lulus schema dan 121 ID di Actions; E2E JNI dan audit lisensi isi APK belum ada; audit POM dependensi runtime Gradle dan gate rilis tersedia, run Gradle nyata pertama gagal dan penyebab belum diketahui; smoke 100k×30/cancel dan perbandingan median base/kandidat otomatis lulus di Actions; bootstrap 5.000× belum ada |
| B.7 dokumentasi/status | `README.md`, `docs/STATUS.md`, `docs/ci/`, `scripts/status.sh` | Parsial; status dapat dihasilkan otomatis, katalog/oracle nyata belum tersedia |
| B.8–B.10 fallback, fase, DoD | `platform.md`, `docs/blockers/platform.md` | Belum selesai; dua putaran Completion Audit belum dilakukan |

## Bukti tambahan 2026-12-16

- Android standalone main `4d025ce`: `49805315638` lulus unit/lint/debug,
  pemeriksaan ABI/ELF/ZIP/signature dan skrip kandidat debug-signed nyata;
  bridge JNI, audit distribusi dan release produksi belum dibuktikan.
- CORE main `c4740f4`: Rust CI `49806301415` lulus clippy, workspace, NIST,
  metadata SPDX dan cargo-deny, tetapi fmt gagal; guard `49806301325` dan
  katalog nyata `49806301283` lulus. OLS oracle masih partial karena SE hilang.
- Pelanggaran prefix diuji dengan repositori Git sementara, bukan PR melanggar
  pada branch baru: pembatasan branch sesi menghalangi eksperimen GitHub itu.
