# Sondasi katalog mesin nyata

Sondasi Rust ini memanggil langsung `statforge::list_methods()` dari crate
`rust-core/stat-ffi`, lalu mengeluarkan JSON mentah ke stdout. Ia tidak membuat
hasil palsu atau mengubah kode CORE. Jalankan ketika crate dan API tersebut ada:

```sh
cargo run --quiet --manifest-path qa/engine-probe/Cargo.toml > /tmp/catalog.json
python3 qa/contract-tests/check_catalog.py /tmp/catalog.json
```

Checker membutuhkan `jsonschema` dan memvalidasi schema serta semua ID A.8.
Ini bukan tes UniFFI/JNI dan belum menguji pekerjaan asinkron, dataset, atau
perbandingan angka dengan oracle R. Jika crate/API belum tersedia, tes tidak
boleh dilaporkan lulus; jika API berubah, perbaiki adaptor sesuai kontrak nyata.
