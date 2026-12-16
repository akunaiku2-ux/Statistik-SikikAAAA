# APP → CORE: efek samping dan metadata dataset setelah runScript

`EngineSession.runScript(language, source, datasetId)` mengembalikan job, tetapi kontrak saat ini tidak menjelaskan apakah skrip boleh mengubah dataset/sesi, bagaimana perubahan dilaporkan, atau bagaimana APP memperoleh `DatasetInfo` dan revisi baru setelah job sukses, gagal, atau dibatalkan. Mohon definisikan atomisitas, efek samping masing-masing terminal state, dan jalur kontraktual untuk mengambil metadata dataset terbaru (termasuk undo/redo) tanpa membuka ulang sumber lama.

Sementara itu APP menganggap skrip bisa memiliki efek samping, membuang metadata/form/cache dataset aktif setelah percobaan skrip dan meminta pengguna membuka dataset kembali. Ini mencegah UI memakai revisi lama, tetapi bisa menyembunyikan perubahan sesi yang belum diekspor; belum dapat dinyatakan interoperabel dengan engine nyata.
