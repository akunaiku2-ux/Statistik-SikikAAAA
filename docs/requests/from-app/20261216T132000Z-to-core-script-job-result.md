# APP → CORE: bentuk hasil job skrip

Pada `origin/main` commit `c4740f4`, implementasi `stat-ffi/src/lib.rs` fungsi `run_script` mengembalikan `JsonValue::Array(results)` sebagai `result` job sukses. Kontrak A.7.3/A.7.1 dan `contracts/v1/job-poll.schema.json` mendeskripsikan `result` sebagai objek Result tunggal, dan APP melakukan decode ke `AnalysisResult`. Akibatnya array tidak dapat ditampilkan oleh APP. ID `script.run.*` masih `planned`, sehingga APP menonaktifkan Run skrip saat ini; tidak mengklaim bug ini terjadi pada UI produksi yang aktif.

Mohon tentukan bentuk yang kompatibel dengan kontrak: misalnya satu objek Result dengan blok hasil tiap perintah, atau proses amandemen aditif dan fixture/schema untuk batch. Sertakan perilaku error parsial, urutan hasil, dan efek samping dataset. APP tidak akan menebak struktur/angka atau membuka hasil secara tidak aman.
