# Verifikasi independen NIST Longley

Crate uji terpisah memanggil `stat-linalg::Matrix::solve_least_squares` menggunakan 16 observasi dan tujuh koefisien bersertifikat di `tools/oracle_r/nist/Longley.dat`. Jalankan `cargo test --manifest-path qa/nist-check/Cargo.toml` ketika crate CORE ada.

Longley adalah masalah sulit dan angka NIST memiliki presisi desimal terbatas. Kasus ini menggunakan toleransi relatif `1e-10` dengan batas absolut minimum `1e-10` untuk membandingkan terhadap nilai NIST yang dibulatkan. Ini **bukan** pengganti gerbang Charter selisih absolut `1e-10` Rust-versus-R: uji tersebut masih perlu adaptor mesin. Jangan menurunkan toleransi untuk menyembunyikan kegagalan.

Tes juga mencakup Norris (dengan intersep) dan NoInt1 (tanpa intersep), masing-masing menggunakan koefisien tersertifikasi dalam salinan beratribusi. Ketiganya adalah uji `stat-linalg`, bukan `run_method`.
