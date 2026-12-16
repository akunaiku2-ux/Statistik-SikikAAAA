# Pengukuran kinerja awal

`ci-performance.yml` membangun probe release dan memanggil API engine nyata
untuk ringkasan **100.000 baris × 30 kolom**. Waktu dihitung dari pemanggilan
`run_method` sampai hasil selesai; memori `VmHWM` Linux adalah puncak RSS seluruh
proses dan mencakup pembuatan dataset. Satu job lain dibatalkan segera dan
harus mencapai status `cancelled` dengan `E_CANCELLED` dalam <=1 detik.

Hasil JSON dan ringkasan disimpan sebagai artefak. Tanpa baseline tepercaya dari
runner yang sebanding, skrip jelas menyatakan **regression comparison NOT RUN**;
ini bukan bukti tidak ada regresi. `python3 qa/perf/compare.py current.json
--baseline baseline.json` gagal untuk peningkatan waktu atau puncak RSS >25%.
Belum ada penyimpanan baseline antar-commit otomatis, bootstrap 5.000× atau
metodologi statistik pengukuran berulang; jangan mengklaim gerbang performa
lengkap. Ukur beberapa kali dan kendalikan variasi runner sebelum menetapkan
baseline. Ini pengujian API Rust langsung, bukan UniFFI atau Android.
