# Host native bridge dan oracle (bukan Android)

CI membangun `libstatforge.so` host dan generator UniFFI terkunci, menghasilkan
binding Kotlin, lalu mengompilasi binding bersama `NativeEngineGateway` dan
antarmuka engine aktual dalam project JVM terpisah. JNA versi jar desktop memuat
cdylib host; tes memuat sample, menjalankan summary dan membandingkan error JSON
gateway byte demi byte dengan error binding langsung. XML diverifikasi memuat
keempat testcase yang diwajibkan, masing-masing tepat sekali dan lulus.

Dua testcase lain memuat masing-masing 12 fixture R summary dan 12 OLS sebagai
CSV sementara; nilai/missing diperiksa kembali setelah diimpor melalui gateway,
request dijalankan lewat binding dan hasil poll dibandingkan secara independen.
Untuk OLS pemetaan peran (`y`/`x` menjadi `dependent`/`predictors`) dan opsi
(`intercept` menjadi `include_intercept`) eksplisit; koefisien, standard error,
R² dan derajat bebas diperiksa, hasil parsial gagal. Run `50029874909` lulus
12/12 untuk masing-masing metode pada toleransi fixture absolut 1e-10.

Ini menjembatani Kotlin/JNA dan Rust **di host Linux**, bukan Android JNI,
instrumentasi APK, ABI arm64, atau bukti perangkat. Tidak mencakup metode lain,
profil non-neutral atau seluruh kasus tepi. Dependency project uji ini bukan
deklarasi dependensi APK dan belum mempunyai verifikasi Gradle lockfile.

Tes keempat menjalankan 12 fixture OLS tiga prediktor dengan data/missing yang
diperiksa setelah impor CSV, lalu pembanding memeriksa hasil terhadap R pada
batas absolut 1e-10. CI PR `50045404087` dan main `50045905495` lulus keempat tes dan 12/12
perbandingan multivariat. Ini host JNA, bukan Android/JNI pada perangkat, dan
tidak meniadakan masalah polynomial #59.
