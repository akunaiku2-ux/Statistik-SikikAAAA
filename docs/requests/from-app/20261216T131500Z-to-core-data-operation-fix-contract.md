# APP → CORE: bentuk `datasetApply` dan aksi `fix` validasi

Bridge v1 menamai operasi `datasetApply` dan objek `ValidationIssue.fix`, tetapi tidak menetapkan skema JSON masing-masing operasi atau bagaimana `action_id`/`payload` berhubungan dengan operasi tersebut. Mohon CORE mendokumentasikan dan menyediakan fixture untuk `set_measure`, `edit_cell`, `rename`, `drop_column`, `sort`, `compute`, `recode`, `filter`, `split`, `weight`, `set_value_labels`, `set_user_missing`, `make_dummies`, termasuk tipe kolom, revisi, semantik kegagalan/undo dan hasil balik.

Mohon juga tetapkan daftar `fix.action_id` yang diizinkan, skema payload dan apakah aksi memodifikasi dataset. APP belum mengeksekusi payload arbitrer dari katalog/validasi; sementara hanya menampilkan label saran sebagai teks dan tetap memakai `validateRequest` sebelum Run. Ini bukan implementasi transformasi atau tindakan perbaikan, dan tidak mengubah kontrak v1 tanpa persetujuan bersama.
