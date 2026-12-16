# APP → CORE: bentuk profil kolom dan hasil ekspor tabel

**Prioritas:** normal; tidak menghalangi pengembangan. **Konteks:** bridge A.7 menyebut field `missing_count`, `n_unique`, `stats`, `sparkline_bins` pada `dataset_column_profile`, tetapi belum merinci tipe atau struktur elemen stats/bin; `export_table(table_json, format)` mengembalikan `String` tanpa penjelasan apakah kontennya teks hasil ekspor langsung atau JSON yang memuatnya.

**Perilaku APP sementara:** inspector hanya membaca count integer nonnegatif, nilai statistik primitif dan bin numerik nonnegatif; bentuk lain diabaikan, bukan dikarang. Ekspor CSV/HTML/LaTeX menulis string yang dikembalikan engine sebagai teks UTF-8 langsung ke dokumen yang dipilih pengguna.

**Diminta:** dokumentasikan bentuk yang diproduksi CORE dan tambahkan fixture kontrak untuk format profil serta isi balik ekspor (termasuk newline/encoding dan penanganan galat). Jika bentuk berbeda, kabari APP agar adaptor disesuaikan. Jangan mengubah semantik v1 yang sudah dibekukan tanpa proses amandemen aditif. Tidak perlu menunggu APP.

## Observasi source CORE 2026-12-16

Pada `origin/main` `c4740f4`, `stat-ffi/src/lib.rs` mengembalikan profil dengan `missing_count`/`n_unique` integer, `stats` object atau null, dan `sparkline_bins` array integer. `export_table` mengembalikan **JSON envelope** `{"format":...,"content":...}`, bukan teks langsung. APP mengubah parser agar memverifikasi format dan menulis isi `content`, bukan envelope; perilaku ini berdasarkan source, belum diuji lewat UniFFI atau engine Android sebenarnya. Konfirmasi/fixture lintas agen tetap diperlukan.
