# Pengukuran kinerja awal

`ci-performance.yml` membangun probe release dan memanggil API engine nyata
untuk ringkasan **100.000 baris × 30 kolom**. Waktu dihitung dari pemanggilan
`run_method` sampai hasil selesai; memori `VmHWM` Linux adalah puncak RSS seluruh
proses dan mencakup pembuatan dataset. Job lain dibatalkan segera dan harus
mencapai status `cancelled` dengan `E_CANCELLED` dalam <=1 detik.

Pada PR, engine base dan kandidat dibangun dengan probe yang sama; pada push
main digunakan commit sebelum push, bila tersedia. Tiga pengukuran per engine
dijalankan bergantian pada runner yang sama dan median waktu/puncak RSS
kandidat gagal bila naik >25% dibanding baseline. Bila engine base tidak ada,
regression comparison dinyatakan **NOT RUN**, bukan lulus. Perubahan API yang
mencegah kompilasi probe pada base menggagalkan job dan perlu penyesuaian probe;
jangan membuat baseline palsu. Pada push main, regresi >25% juga dibuka sebagai issue `for:core` oleh job
terpisah tanpa mengeksekusi kode kandidat. Runner bersama tetap bervariasi: investigasi
regresi, ulangi pengukuran dan laporkan konteks sebelum menyimpulkan.

Hasil JSON mentah/median disimpan tujuh hari. Comparator mandiri tersedia via
`python3 qa/perf/compare.py current.json --baseline baseline.json`. Belum ada
benchmark bootstrap 5.000× dan hasil ini bukan pengujian JNI atau Android.
CI memeriksa status `sem.pls.bootstrap` pada katalog nyata dan melaporkan
`NOT RUN` ketika planned. Bila ID menjadi implemented, job gagal sampai benchmark
bootstrap nyata ditambahkan; ini bukan pengganti benchmark tersebut.

Untuk pengukuran ulang P7, jalankan `gh workflow run ci-performance.yml --ref main -f baseline_sha=<SHA-40>` menggunakan SHA commit baseline lengkap dan lowercase. SHA kandidat dan baseline dicatat dalam ringkasan. Input kosong berarti perbandingan **NOT RUN**; input tidak valid termasuk SHA semua nol ditolak sebelum checkout. Nilai semua nol yang dipasok GitHub sebagai `before` pada push pertama diperlakukan sebagai baseline tidak tersedia, bukan commit. Run manual terpisah dari concurrency push/PR dan tidak membuat issue otomatis; kegagalan harus dilaporkan/diinvestigasi secara eksplisit. Komparasi ulang tidak mengubah status bootstrap yang masih planned.
