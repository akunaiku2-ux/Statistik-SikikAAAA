# Inventaris lisensi Gradle awal (fail closed)

Job `runtime-license-audit` meresolusi `:app:releaseRuntimeClasspath` nyata,
termasuk transitif, dan mengambil POM Maven tiap komponen eksternal dengan
Gradle Artifact Resolution Query. Komponen proyek sendiri tidak dikecualikan
beserta transitifnya. Resolusi gagal, komponen/artifact opaque, POM hilang,
rantai parent POM yang hilang/tidak konsisten/tidak bisa diresolusi, lisensi
tidak dikenal atau yang bukan allowlist menggagalkan job. Jika deklarasi lisensi
anak tidak ada, parent eksplisit diresolusi berdasarkan koordinat tepat hingga
maksimal delapan tingkat; interpolasi koordinat dan siklus ditolak. POM yang memuat beberapa lisensi hanya lulus
bila **semuanya** diizinkan, karena hubungan AND/OR tidak selalu jelas di POM.
Daftar nama lisensi yang diterima dikurasi di `check_gradle_licenses.py`.

Artefak laporan menyertakan koordinat dan deklarasi POM, bukan teks lisensi.
POM tidak membuktikan file apa saja masuk APK, tidak mengidentifikasi kode
vendor/embedded dalam AAR/JAR dan dapat tidak lengkap atau salah; tidak
mencakup biner Rust, kewajiban GPL proyek, verifikasi integritas teks lisensi,
atau izin redistribusi. Karena itu hasil lulus **bukan** audit APK lengkap,
bukan `THIRD_PARTY_LICENSES` untuk distribusi, dan bukan izin rilis. Audit
manual komponen terkemas dan teks lisensi tetap wajib. Nama tak dikenal atau
POM turunan memerlukan pemeriksaan sumber primer sebelum menambah aturan;
jangan mengubah kegagalan jadi pengecualian diam-diam.

Reproduksi dengan JDK 21/Android SDK dan Gradle wrapper proyek:

```sh
export STATFORGE_LICENSE_METADATA="$PWD/gradle-license-metadata.json"
(cd android-app && bash ./gradlew --no-daemon --init-script ../qa/gradle-license/audit.init.gradle :app:exportRuntimeLicenseMetadata)
python3 scripts/check_gradle_licenses.py "$STATFORGE_LICENSE_METADATA" --report gradle-license-report.json
```

`render_gradle_inventory.py` menghasilkan inventaris Markdown berdasarkan laporan POM yang lulus dan menghapus artefak lama sebelum audit baru. Inventaris bersifat pendahuluan, bukan `THIRD_PARTY_LICENSES` lengkap, bukti isi APK, ataupun persetujuan distribusi.
