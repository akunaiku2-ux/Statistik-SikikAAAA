# Blocker CORE

**Diperbarui:** 2026-12-16 (UTC)
**Status:** aktif — C1 masih belum dapat dikompilasi/type-check atau diikat ke UniFFI Android.

## 1. Toolchain Rust, registry, dan target Android tidak tersedia/terverifikasi

`rustc`, `cargo`, `rustup`, `cargo-ndk`, Android NDK, dan R tidak tersedia pada `PATH`; cache source Cargo kosong. Akses ke crates.io tidak termasuk host yang diizinkan sandbox. Konsekuensinya: source Rust baru belum di-type-check, versi/lisensi transitif UniFFI dan crate I/O belum bisa diverifikasi, tes Rust belum berjalan, dan `.so` ARM64/page-size 16 KB belum bisa dibuat.

### Jalan keluar yang sudah dicoba

1. **Pencarian executable lokal:** `command -v` untuk `rustc`, `cargo`, `rustup`, `cargo-ndk`, dan `Rscript`; pemeriksaan direktori lazim (`/usr/bin`, `/usr/local/bin`, `/opt`, home); tidak ditemukan executable.
2. **Pencarian instalasi Rustup/cache:** `/root/.rustup`, `/home/user/.rustup`, `/usr/local/rust`, `/opt/rust`, target terpasang, serta `${CARGO_HOME:-$HOME/.cargo}/registry/src`; tidak ada atau kosong.
3. **Paket Debian offline:** `dpkg-query -W rustc cargo` tidak menemukan paket, cache `.deb` kosong, metadata APT tidak tersedia, dan `apt-get install --dry-run --no-download rustc cargo` menghasilkan `E: Unable to locate package rustc` dan `cargo`.
4. **Paket Rust WASI:** metadata/README `@ai-ecoverse/wasi-rustc` dan `@ai-ecoverse/wasi-cargo` menunjukkan target WASI, bukan host Linux/Android; tidak digunakan sebagai compiler native.
5. **Paket NPM `rustc@1.74.0`:** `npm pack` mengunduh tarball sementara ke `/tmp`; binary `rustc`, `cargo`, `rustdoc` yang terbundel adalah Mach-O macOS (loader `/usr/lib/dyld`), sehingga tidak bisa dipakai di host Linux. Installer paket juga merujuk `static.rust-lang.org` yang tidak diizinkan.
6. **Paket PyPI bernama `rustc`:** `python3 -m pip index versions rustc` tidak menemukan distribusi.
7. **Kandidat NPM Linux `@rusttonpm/rustc-linux-x64`:** registry menyatakan paket biner nightly besar dan bertanda tangan NPM, tetapi metadata menunjuk `https://example.com/placeholder.git`, author kosong dan hanya satu maintainer; provenance source upstream/identitas binary tidak dapat diverifikasi. Paket serta binary-nya **tidak dipasang atau dijalankan** karena tidak pantas dipercaya sebagai compiler yang akan membaca workspace dan environment sesi.
8. **NDK/lingkungan terkait:** `ANDROID_NDK_HOME`/`ANDROID_NDK_ROOT` tidak diset; `Rscript` tidak ada. Akses crates.io tidak tersedia untuk memeriksa versi registry dan lisensi transitif sesuai A.9.

### Fallback yang dijalankan

- Workspace dependency-free dengan lima crate sudah ditulis. Cakupan yang benar-benar ada: Matrix/QR/OLS, Dataset bertipe/window, deskriptif/OLS, 121 ID katalog (2 implemented, 119 planned), parser skrip subset yang menolak opsi tak dikenal, JSON parser/serializer, facade session/job, serta cancellation atomik yang diteruskan ke loop numerik dan pengurutan kuantil. Inventaris tes tertulis: data 5, engine 14 + registry 3, linalg 8, bahasa 5, JSON 4, facade FFI 10, smoke integration 1 (total 50); facade kini memiliki tes pembatalan end-to-end summary Job dengan target <=1 dtk. Semua tes Rust belum dikompilasi/dijalankan.
- Tree-sitter Rust (`tree-sitter==0.25.2`, `tree-sitter-rust==0.24.2`) mengenali semua 8 file `*.rs` di `rust-core` dengan `syntax errors/missing nodes: 0`; Python `tomllib` mem-parsing seluruh manifest. Python mirror merge-sort cocok dengan `sorted()` untuk panjang 0–2.048. Ini **bukan** kompilasi/type-check atau eksekusi Rust.
- `python3 -m unittest discover -s qa/guard -p 'test_*.py' -v`: 9/9 tes guard lulus. `jsonschema==4.23.0` dipasang hanya ke `/tmp/arena-jsonschema`; `python3 -m unittest discover -s qa/contract-tests -p 'test_*.py' -v`: 4/4 tes schema lulus. Keduanya bukan tes engine Rust dan tidak memvalidasi keluaran Rust nyata.
- Perbandingan registry Python menemukan 121/121 ID A.8 dalam urutan sama; `git diff --check` exit 0; pencarian sumber tidak menemukan `unsafe`, `todo!()` atau `unimplemented!()`.
- GitHub Issue #9 melaporkan `cargo fmt --all -- --check` gagal pada `stat-linalg/src/lib.rs`; arm `VectorLengthMismatch` telah dibungkus manual sesuai diagnostik dan koreksinya dipush di PR #11. Issue #9 tetap terbuka karena run PR terbaru `49799201886` hanya menguji Guard/ownership/actionlint, bukan rustfmt. `gh run view 49793013082 --log` berakhir EOF; laporan tes Rust/NIST pada head PLATFORM saat itu bukan validasi terhadap C1 saat ini.
- Unit tes Rust tertulis tetapi **belum pernah dikompilasi/dijalankan**. Empat gerbang dicoba dari `rust-core`: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, dan `cargo deny check`; semuanya berhenti exit 127 dengan `/bin/bash: cargo: command not found`. Binding UniFFI, build NDK dan `readelf` juga belum dapat dijalankan.

### Batas C1 yang tersisa

`stat-ffi` sekarang merupakan facade Rust/JSON standar-library, bukan UniFFI dan bukan JNI-loadable `libstatforge.so`. `dataset_open`, `dataset_apply`, file save/history, empat dataset contoh, model/proyek dan operasi lain yang menunggu fase berikutnya mengembalikan error eksplisit; hasilnya tidak dipalsukan. Job meneruskan flag `AtomicBool` (store Release/load Acquire) ke summary, OLS dan QR; loop berat memeriksa paling banyak tiap 1.024 elemen dan ada tes sumber dengan batas satu detik. Karena Cargo tidak ada, pembatalan ini **belum dibuktikan melalui eksekusi**. OLS yang tersedia hanya koefisien dan kecocokan—belum standard error, uji inferensial atau opsi profil.

Selesaikan sebanyak mungkin fallback C1 tanpa mengklaim fase selesai. Hambatan hanya dapat diangkat setelah compiler yang provenance-nya layak dan akses registry/NDK terverifikasi tersedia, lalu seluruh gate Rust/Android dijalankan.

## 2. Lisensi root belum selaras dengan Charter

`LICENSE` root menyatakan GNU GPL v3; Charter A.9 mensyaratkan dependency yang ditautkan ke APK permisif. PLATFORM telah menjawab permintaan CORE melalui `docs/requests/from-platform/20261216-to-core-license-policy.md`: jangan mengubah GPL atau menandai crate sebagai MIT/Apache tanpa otorisasi; lisensi akar dan lisensi dependency pihak ketiga adalah persoalan berbeda. Untuk mengatasi Issue #10 tentang metadata, kelima manifest Cargo kini mencantumkan `license = "GPL-3.0-only"`, sesuai teks lisensi yang ada dan tanpa klaim relisensi. Python `tomllib` dapat memvalidasi nilai tersebut, tetapi percobaan `cd rust-core && cargo deny check` berhenti exit 127 (`cargo: command not found`); Issue #10 tetap terbuka sampai pemeriksaan Cargo-deny nyata tersedia. Hak/cakupan distribusi kode proyek dan kelayakan APK masih belum dibuktikan. CORE tidak mengubah file PLATFORM atau mengklaim rilis legal; audit atribusi/dependency dan konfirmasi hak tetap terbuka.

## 3. Batas branch Arena

Prompt CORE menyebut prefix `agent-core/`, tetapi konteks sesi mewajibkan tetap di `arena/d83567af-statistik-sikikaaaa` dan melarang pindah branch. Seluruh pekerjaan tetap pada branch aktif; branch lain tidak dibuat.

## Catatan GitHub

Repositori dapat diakses melalui `origin` dan `gh`. `origin/main` terverifikasi di `190bb7d`; PR CORE #5 sudah merged, PR PLATFORM #8 dan PR CORE #11 masih terbuka. Issue #9 tetap terbuka karena format `VectorLengthMismatch` belum diverifikasi oleh rustfmt. Issue #10 tetap terbuka setelah metadata `GPL-3.0-only` ditambahkan ke kelima manifest; Cargo-deny belum tersedia. HEAD PR #11 saat pembaruan ini `0c6af4d`; run `49799201886` lulus `guard`, `ownership`, `actionlint`, tanpa job Rust/format/license. Workflow Rust belum ada dan Cargo lokal tidak tersedia. Label `for:platform` belum tersedia, jadi request CI Rust dicatat di `docs/requests/from-core/20261216T123335Z-to-platform-rust-ci-for-core.md`; kebijakan lisensi PLATFORM tercatat di `docs/requests/from-platform/20261216-to-core-license-policy.md`.
