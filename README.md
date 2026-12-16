# StatForge

StatForge direncanakan sebagai aplikasi statistik Android yang berjalan di perangkat, dengan mesin Rust dan antarmuka Android. Proyek masih dalam tahap awal; repositori saat audit hanya berisi lisensi dan belum memiliki mesin atau aplikasi yang dapat dibangun.

Tiga peran direncanakan: CORE untuk mesin, APP untuk aplikasi, dan PLATFORM untuk infrastruktur, pengujian independen, serta rilis. Kesepakatan antarmuka terdapat di [Charter](docs/CHARTER.md); instruksi PLATFORM lengkap disimpan di [master prompt](docs/progress/platform-master-prompt.md).

## Pemeriksaan lokal yang tersedia

Diperlukan Python 3 dan Git. Untuk pemeriksaan alignment juga diperlukan `readelf`.

```sh
python3 -m unittest discover -s qa/guard -v
scripts/verify_elf_alignment.sh path/ke/library.so
# atau: scripts/verify_elf_alignment.sh path/ke/aplikasi.apk
```

Pemeriksa alignment memeriksa segmen ELF `LOAD` setiap library di APK; ia **belum** memverifikasi alignment entri ZIP APK atau membuktikan kompatibilitas aplikasi 16 KB secara keseluruhan. Pembangunan APK dan pengujian mesin belum tersedia sampai proyek APP dan CORE hadir.

Lihat [status](docs/STATUS.md) dan [progres PLATFORM](docs/progress/platform.md) untuk pekerjaan dan keterbatasan aktual.
