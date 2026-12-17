# Jejak persyaratan PLATFORM (awal; audit penyelesaian belum dilakukan)

| Kelompok | Implementasi/bukti | Status |
|---|---|---|
| Simpan prompt dan Charter | `platform-master-prompt.md`, `docs/CHARTER.md` | Disalin; cek byte di sesi ini |
| P0 audit | `platform.md`, ADR PLATFORM-0001 | Awal |
| B.2 CI, cache, rilis | `ci-guard.yml`; validasi YAML lokal | Parsial; cache dan workflow tersedia, build Android dan kandidat debug-signed lulus, Rust/cargo-deny lulus `49818331058`; signing produksi belum diverifikasi |
| B.3 kepemilikan | `.github/ownership.yml`, `scripts/check_ownership.py`, `qa/guard/` | Parsial; 9 tes unit/integrasi termasuk status; pemindai sederhana; belum PR uji atau kebijakan tepercaya dan penegakan tepercaya |
| B.4 bridge/ELF | `scripts/verify_elf_alignment.*`, `scripts/check_bridge_readiness.py`, `qa/bridge/` | Parsial; bridge tersedia dan native APK/ELF diuji; JNI/perangkat belum terbukti |
| B.5 oracle R/harness | `tools/oracle_r/`, `qa/oracle-harness/`, `ci-oracle.yml` | Parsial: 120 fixture dari 10 metode diregenerasi native R di `49826308597`; OLS dan deskriptif masing-masing 12/12 lulus terhadap engine nyata dan guard mencakup dua ID implemented pada exact main `aafb62d` di `49826495468`. Delapan metode lain masih planned; profil, kasus tepi, dan JNI belum lengkap |
| B.6 schema, E2E, performa, lisensi | `contracts/v1/`, `qa/contract-tests/`, `ci-contract.yml` | Parsial: 8 skema, pemeriksa katalog, metadata lisensi dan konfigurasi cargo-deny tersedia; katalog CORE nyata SHA 8bae70a lulus schema dan 121 ID di Actions; E2E JNI dan audit lisensi distribusi isi APK belum terbukti; audit POM dependensi runtime Gradle pada CI `49818331148` lulus setelah resolusi parent, gate rilis tersedia; smoke 100k×30/cancel dan perbandingan median base/kandidat otomatis lulus di Actions; bootstrap 5.000× belum ada |
| B.7 dokumentasi/status | `README.md`, `docs/STATUS.md`, `docs/ci/`, `scripts/status.sh` | Parsial; status dapat dihasilkan otomatis; bukti katalog dan oracle nyata ada namun generator melaporkan data lokal yang belum tersedia secara jujur |
| B.8–B.10 fallback, fase, DoD | `platform.md`, `docs/blockers/platform.md` | Belum selesai; dua putaran Completion Audit belum dilakukan |

## Bukti tambahan 2026-12-16

- Android standalone main `4d025ce`: `49805315638` lulus unit/lint/debug,
  pemeriksaan ABI/ELF/ZIP/signature dan skrip kandidat debug-signed nyata;
  bridge JNI, audit distribusi dan release produksi belum dibuktikan.
- CORE main `c4740f4`: Rust CI `49806301415` lulus clippy, workspace, NIST,
  metadata SPDX dan cargo-deny, tetapi fmt gagal; guard `49806301325` dan
  katalog nyata `49806301283` lulus. CORE `142b273` kemudian lulus fmt dan 12/12 OLS pada `49816496496`; Rust/cargo-deny PR tree lulus `49818331058`. Regresi fmt CORE #19 diperbaiki di #21, terverifikasi pada `49822081462` dan masuk main `12789e5`.
- Pelanggaran prefix diuji dengan repositori Git sementara, bukan PR melanggar
  pada branch baru: pembatasan branch sesi menghalangi eksperimen GitHub itu.

- CI `49822424578` lulus probe batch skrip dua perintah untuk provenance, tidak ada hasil parsial pada satu error runtime dan jendela baris/revision yang tidak berubah; bukan JNI atau bukti seluruh bahasa. CI NIST `49822733604` membandingkan nilai observasi, koefisien dan standard deviation Norris dan NoInt1 terhadap sumber primer, selain Longley.

- Pembaruan bridge/E2E: `ci-bridge.yml` pada `5c8282a` run `49859794861` lulus host binding, ELF ARM64, build dan tes JVM serta audit APK/POM memakai lock sementara; bridge **sudah tersedia**, tetapi JNI/device belum terbukti. `ci-e2e.yml` menyediakan dispatch diagnostik lock sementara dan pemeriksaan XML fail-closed; dua tes negatif/positif verifier lokal lulus. Ini belum memenuhi DoD E2E perangkat.
- Dispatch E2E `49942571642` pada `fdd41de` membangun APK native dan test APK terhadap lock sementara, tetapi gagal pada gate KVM sebelum emulator/tes. Ini bukti kompilasi, bukan perangkat. PR compile `49942579112` gagal resolusi plugin Kotlin Gradle; belum ada bukti penyebab atau hasil ulang.
- Dispatch `49944305274` menggunakan lock sementara dengan SHA-256 `edf918e39fb9ac4752afd318001f887fbed2b6cc549d444b54db160132d3a6dd`: APK native/test dikompilasi dan engine x86_64 terdeteksi, namun KVM tidak tersedia; tidak ada hasil JNI/perangkat. Pada main `eafa8cd` sample smoke belum diimplementasikan (issue CORE #22).

- CORE #33 masuk main `066e3b4` dengan Cargo.lock teradopsi. Probe survey+summary host `49946404378` untuk `912e087` lulus. Dispatch `49946547537` dengan lock teradopsi mengompilasi APK native/test dan menemukan engine x86_64, tetapi gagal pada gate KVM; JNI belum dieksekusi.
- CI `49992721573` membuat `THIRD_PARTY_LICENSES.DRAFT.md` dari audit POM dan bukti sumber Cargo nyata; draft secara eksplisit belum lengkap dan bukan persetujuan distribusi. Pada APK debug yang sama, byte graphics-path/JNA cocok dengan kandidat cache Gradle yang dilaporkan, dan engine cocok hasil build ARM64; varian release dan atribusi lisensi belum terbukti.
- `ci-oracle.yml` run `50000566320` pada `b15fdec` lulus comparator independen NIST Norris dan NoInt1 melalui facade host untuk estimasi dan standard error koefisien pada toleransi absolut 1e-10, selain fixture R OLS/summary dan kasus tepi. Ini bukan JNI, bukan semua statistik tersertifikasi, dan bukan pengganti perbandingan Rust-vs-R untuk seluruh metode.
- Run `50029874909` membandingkan 12/12 summary dan 12/12 OLS dengan fixture R lewat `NativeEngineGateway`, binding Kotlin UniFFI dan JNA/cdylib **host**; data impor diperiksa kembali dan hasil OLS parsial gagal. Ini bukan instrumentasi Android, uji perangkat, atau seluruh metode.
- Run rilis main `50026943347` menyertakan dan meng-checksum laporan rekonsiliasi arsip Cargo ke kandidat; ini mengikat integritas berkas, bukan autentikasi asal, atribusi APK lengkap atau izin distribusi. Enam komponen belum memiliki berkas sumber lisensi dan tujuh memiliki peringatan review.
- `qa/oracle-harness/Cargo.toml` dan `src/main.rs` kini menjalankan fixture lewat facade Rust dan membuat laporan per metode. CI `50034379597` lulus `cargo test/run --locked`: 24 numerik pass, 96 planned menghasilkan error planned dengan request minimal; tidak ada klaim numerical pass untuk planned. Lock terpisah dicek sebagai subset checksum registry lock CORE. Ini belum JNI dan belum ratusan kasus lintas seluruh registri/profil.

## Bukti siklus lanjutan

- **NIST source/polynomial:** `tools/oracle_r/nist/{Filip,Wampler1}.dat`, parser dan `ci-nist.yml`: sumber primer cocok secara numerik pada `50043251342`; bukan kesamaan seluruh byte. `ci-nist-polynomial.yml` + `qa/engine-probe/check_polynomial_nist.py`: `50043905889` gagal, bukti dan reproduksi di issue #59; bukan JNI atau uji absolut Rust-vs-R.
- **Oracle OLS multivariat:** 12 fixture dan generator `tools/oracle_r/multivariate/`, `generate_multivariate.R`, `qa/engine-probe/check_multi_ols.py`; native R dan facade lulus pada PR `50044971125` dan main `50045216296` dengan batas absolut 1e-10. Empat fixture menguji listwise missing; tidak membuktikan profil selain neutral.
- **Kotlin host bridge:** `qa/host-bridge/` dan `ci-bridge.yml`; main `50045905495` lulus 12/12 OLS multivariat melalui Kotlin/UniFFI/JNA host, bukan perangkat Android. Penyusun issue yang memvalidasi selisih diuji dengan mutasi sintetis `50044971125`, belum membuktikan issue GitHub sungguhan dapat dibuat.
- **Pekerjaan belum selesai:** smoke JNI main/terbaru tetap perlu dibuktikan pada runner KVM, meskipun satu kandidat kemudian lulus (lihat bukti di bawah); kepatuhan distribusi dan signing produksi belum terbukti; metode planned dan bootstrap bukan pass numerik. Matriks ini bukan Completion Audit dua putaran dan tidak mengklaim DoD penuh.
- **Probe split dan independensi dispatch:** PR #66 merge `562f69a` mengganti sepenuhnya probe kandidat dengan probe PLATFORM. `50051823222` (`f55b5ae`) dan `50052117093` (`c6f53ba`) melewati uji nilai summary berkelompok, validasi kesalahan, baris dan riwayat pada host; `50053259584` (`7e448da`) juga lulus kontrak yang sama. Main `50051838736` memverifikasi jalur planned dan nonmutasi saja. Dispatch terdahulu sebelum perbaikan mengeksekusi probe kandidat; bukan bukti independensi binari probe kontrol. Tidak ada bukti JNI dari run-run ini.
- **Instrumentasi APP aktual:** `50059398757` pada APP `a213fbc` dan `50061946271` pada `56f462f` boot emulator dan mendapati kegagalan UI (#69); run kedua menghasilkan 45 passed/16 failed XML records, bukan jumlah kasus unik. Native smoke independen `50060818622` tidak melewati KVM; bukti APP instrumentasi tidak boleh disamakan dengan JNI.
- **Polynomial kandidat:** CORE `dae797a` run `50060765135` lulus Filip/Wampler1 host facade pada toleransi pembanding serta Rust dan oracle default. Ini belum bukti fix di main, belum menutup #59, dan tidak mencakup seluruh statistik atau JNI.
- **Frekuensi host independen:** PR #73 merge `33c13d7`; `50082352639` pada CORE `58458bd` dan `50084116255` pada `317512d` lulus satu kasus hasil replikasi manual summary/OLS (termasuk nol/missing dan undo/redo). Di main `50083708388` bobot masih planned, bukan lulus numerik. Tidak mencakup kombinasi filter/split atau JNI.
- **APP instrumentasi terbaru:** `50083887606` pada `4655c95` boot emulator tetapi gagal: 46 passed/15 failed record XML, bukan hitungan tes unik; rincian #69. Pemeriksaan host dan APK bukan pengganti smoke JNI.

- **JNI emulator kandidat:** PR #76 merge `4700fb3`; [run `50089339906`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50089339906) pada tree APP `19bcd19b5d0b12319028b244d8454dfcc9061b6e` memverifikasi x86_64 engine di APK dan tepat satu hasil lulus `NativeEngineSmokeTest.realBridgeLoadsSampleAndRunsSummary` setelah boot emulator. Tes memuat gateway nyata, sample, dan summary melalui bridge. Ini tidak mencakup main/head terbaru, suite UI, perangkat fisik, semua API, atau approval rilis.
