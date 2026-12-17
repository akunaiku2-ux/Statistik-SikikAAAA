# Kandidat build Android

`release.yml` dipicu oleh perubahan terkait pada `main` dan tag `v*`; run rilis yang sedang berjalan tidak dibatalkan oleh commit baru. Jika proyek Gradle belum lengkap, workflow secara eksplisit melewati build. APK debug-signed kandidat telah lulus audit ABI/ELF/ZIP/signature pada Actions; **rilis produksi belum dibuktikan**.

Bila proyek tersedia, workflow terlebih dahulu menjalankan audit POM `releaseRuntimeClasspath` yang fail-closed; kegagalan audit menghentikan kandidat. Audit menghasilkan `GRADLE_RUNTIME_LICENSE_INVENTORY.md` yang diurutkan dari metadata POM terverifikasi dan diunggah bersama bukti audit; file tersebut secara eksplisit bukan kumpulan teks lisensi atau persetujuan distribusi. Pemeriksaan ini masih belum membuktikan lisensi seluruh isi APK. Kemudian `scripts/release_apk.sh` membuat satu kandidat arm64, memeriksa semua segmen ELF 16 KB, ZIP alignment dengan `zipalign -c -P 16`, tanda tangan menggunakan `apksigner verify`, dan SHA-256. Artefak serta catatan dari tiga file progres disimpan tujuh hari. Tanpa secret, yang dibangun hanya APK **debug-signed** berlabel pengujian. Dengan keempat secret, workflow membangun release, melakukan zipalign, menandatangani kandidat, dan menghapus keystore sementara. Konfigurasi secret parsial gagal; secret tidak diteruskan ke proses Gradle.

Secret repositori yang diperlukan untuk kandidat release-signed:
- `STATFORGE_KEYSTORE_BASE64`: isi berkas keystore yang dienkode base64.
- `STATFORGE_KEY_ALIAS`: alias kunci.
- `STATFORGE_STORE_PASSWORD`: kata sandi keystore.
- `STATFORGE_KEY_PASSWORD`: kata sandi kunci.

Jangan masukkan secret ke Git. Nama secret ini belum diuji dengan keystore nyata. Tes lokal menggunakan alat signing/zipalign palsu untuk memeriksa alur dan pembersihan, **bukan** menguji kriptografi atau APK nyata. Workflow mengunggah kandidat sebagai artefak Actions, tidak otomatis mempublikasikan GitHub Release. Sebelum distribusi: selesaikan tes mesin/aplikasi/kontrak/oracle/emulator, audit Cargo dan Gradle, hasilkan `THIRD_PARTY_LICENSES`, serta penuhi kewajiban GPL dan lisensi pihak ketiga. R atau pustakanya tidak boleh masuk APK.

Kandidat juga memuat `APK_CONTENT_INVENTORY.json`: daftar deterministik nama,
ukuran dan SHA-256 tiap file ZIP beserta hash APK keseluruhan. Nama ambigu atau
duplikat ditolak. Inventaris ini membantu memeriksa isi aktual APK, tetapi
**tidak** memetakan kode ke dependensi/lisensi, bukan teks lisensi pihak ketiga,
dan bukan izin distribusi. Inventaris POM, Cargo dan inventaris APK harus
direkonsiliasi sebelum rilis; khususnya file `.so` bawaan AAR perlu ditinjau.

Jika empat secret signing tersedia, skrip menolak kandidat bertanda tangan
saat modul bridge atau `rust-core/Cargo.lock` tidak ada: aplikasi tanpa mesin
tidak boleh diam-diam dianggap kandidat rilis. Ini hanya pemeriksaan prasyarat;
keberadaan file tidak membuktikan JNI, pengujian perangkat, atau kelayakan rilis.

Untuk kandidat dengan bridge native aktif, workflow juga menjalankan
`scripts/audit_cargo_licenses.sh` **sebelum** build/signing: `cargo metadata`
memakai `--locked --all-features`, dan setiap dependensi yang bukan crate
proyek di jalur yang ditentukan diperiksa terhadap allowlist SPDX. Kegagalan
metadata, lock, atau kebijakan menghentikan kandidat; metadata dan log diunggah
sebagai bukti. Audit ini konservatif terhadap seluruh workspace/all-features,
bukan pemetaan paket ke artefak ARM64 atau inventaris teks/notice. CI Rust
masih menjalankan cargo-deny secara terpisah; gate kandidat ini tidak menggantikan
pemeriksaan tersebut maupun persetujuan distribusi.

CI Rust dan kandidat native juga mengumpulkan `cargo-license-source-evidence`:
berkas sumber `LICENSE*`, `LICENCE*`, `COPYING*`, `NOTICE*`, `AUTHORS*` serta `license_file`
yang ditemukan untuk setiap paket metadata Cargo, bersama hash dan laporan
paket yang tidak memiliki bukti. Hasil dibatasi ke workspace/Cargo home, ditolak
bila melintasi root paket, dan disimpan sebagai artefak CI terpisah. Ini
**bukan** `THIRD_PARTY_LICENSES` lengkap: metadata mencakup dependensi host/dev,
pengumpulan heuristik dapat melewatkan teks atau notice, AUTHORS/NOTICE saja tetap diperingatkan, dan belum ada pemetaan
ke isi APK, audit kewajiban atau persetujuan distribusi.

Bridge CI membandingkan hash dua file native APK debug dengan library Rust
ARM64 hasil build dan `libjnidispatch.so` di AAR JNA 5.18.1 yang ditemukan pada
cache Gradle. `native-byte-evidence.json` juga mencantumkan seluruh file native
APK dan melaporkan sumber hilang/ambigu atau byte berbeda untuk ditinjau;
perbedaan bisa terjadi karena stripping. Perbandingan ini terbatas pada dua
sumber tersebut dan **bukan** pembuktian provenance lengkap, atribusi semua
file, audit notice/lisensi, atau persetujuan distribusi.

Sebagai bantuan mengidentifikasi library native lain, pembanding juga mencari
AAR pada cache **hanya** untuk koordinat dalam laporan POM
`releaseRuntimeClasspath` dan melaporkan kandidat dengan byte yang identik.
APK yang dibandingkan adalah debug, sehingga varian terpilihnya dapat berbeda
dari graf release; beberapa kandidat identik juga mungkin. Kesesuaian byte
hanya petunjuk rekonsiliasi, bukan bukti varian terpilih atau kewajiban lisensi.

Kandidat native juga akan memuat `THIRD_PARTY_LICENSES.DRAFT.md`, dengan
penanda **INCOMPLETE / NOT APPROVED FOR DISTRIBUTION**. Draft merangkum POM,
bukti sumber Cargo yang hash/ukurannya diperiksa ulang, dan empat bukti upstream
manual; file teks yang dikumpulkan disertakan sebagai blok berdasarkan hash.
Draft bukan daftar lisensi final: terdapat sumber yang belum terpetakan,
dependensi Gradle tanpa teks/notice lengkap, bukti upstream yang belum
terverifikasi terhadap artefak teresolusi, dan kewajiban yang belum ditinjau.
Jangan distribusikan kandidat hanya karena draft ini berhasil dibuat.

Sesudah draft ditempel, workflow memvalidasi hash APK terhadap inventaris dan
menghasilkan `SHA256SUMS` untuk APK, inventaris, catatan, serta draft (jika
bridge native aktif, draft wajib ada). Pemeriksaan ini hanya integritas berkas
antar-artifact, bukan tanda tangan tambahan, provenance, atau persetujuan
lisensi/distribusi.

Untuk kandidat native, workflow juga mengikat `APK_NATIVE_EVIDENCE.json` ke
hash APK dan `SHA256SUMS`. Laporan membandingkan isi native kandidat yang sama
dengan library hasil build dan kandidat AAR dari cache berdasarkan graf POM
release. Hilang, ambigu atau berbeda dicatat sebagai perlu tinjauan; byte yang
sama tidak membuktikan pemilihan varian, kewajiban notice, atau izin distribusi.

Pemeriksaan ABI juga menolak file native bernama kanonis `libR.so` dalam APK. Ini hanya deteksi nama yang terbatas: bukan bukti tidak ada R yang diganti nama/ditaut statis, paket R lain, atau kewajiban lisensi. Audit graf, byte APK, dan review distribusi #87 tetap diperlukan.
