# Pengujian kontrak

`python3 -m unittest discover -s qa/contract-tests -v` memvalidasi skema dan contoh sintetis (memerlukan `jsonschema`). Jika keluaran `list_methods()` dari mesin nyata sudah tersedia sebagai file, jalankan:

```sh
python3 qa/contract-tests/check_catalog.py path/ke/catalog.json
```

Pemeriksaan memvalidasi skema, mengembangkan ID yang disingkat dalam registri A.8, memastikan seluruh ID muncul tanpa duplikasi dan menolak teks `panicked at`. ID tambahan tetap diperbolehkan. Contoh sintetis bukan bukti keluaran mesin. Pemeriksaan ini belum memanggil API mesin, memverifikasi `planned` menghasilkan `E_METHOD_NOT_IMPLEMENTED`, determinisme, pembatalan, atau kontrak job aktual.
