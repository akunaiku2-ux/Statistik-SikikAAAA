# storytold / ArtCraft

Sumber: https://github.com/storytold dan https://github.com/storytold/artcraft. API GitHub menyatakan repositori `artcraft` Apache-2.0; workspace juga memiliki `LICENSE-MIT`, jadi ketentuan file individual harus diperiksa sebelum memakai materi apa pun. README `artcraft-native` menyebut UI desktop egui, permukaan gelap, tipografi terpisah dan warna aksi. Inspirasi: pemisahan peran tipografi dan fokus pada alat, bukan menyalin visual. Tidak ada kode/aset yang disalin; struktur UI dan interaksi belum ditelaah lengkap.

Telaah tambahan `artcraft-native/src/theme.rs` commit `a97fe0f4539b86d812b09a0679dfc19c9609f0ea` menemukan pemisahan semantik latar, panel, kontrol, teks, garis dan aksen untuk UI alat desktop. Rancangan StatForge memakai peran warna semantik sendiri melalui Material; angka, aset dan kode sumber itu tidak disalin. Cakupan inspeksi hanya file tema, belum audit seluruh aplikasi atau lisensi per aset.

Telaah `ui/toast.rs` dan `ui/widgets.rs` pada commit yang sama menemukan pemberitahuan sukses/error yang dapat ditutup serta komponen label bagian, tombol dan popover dengan peran berbeda. Untuk StatForge, error perlu tetap dapat dibaca dan ditutup, sedangkan status selesai tidak boleh menyamarkan kegagalan. Ini inspirasi hierarki interaksi desktop, bukan alasan menyalin kode/aset atau menyatakan semua toast/error APP sudah diaudit.
