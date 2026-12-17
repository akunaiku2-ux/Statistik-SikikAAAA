# Native bridge instrumentation smoke

Pada PR terkait, job terpisah mengompilasi APK tes tanpa menjalankan emulator
atau mengklaim tes perangkat. Pada push main yang relevan, jadwal mingguan, atau dispatch manual,
`ci-e2e.yml` menyalin tes independen ke source set test Android dan menjalankannya
pada emulator x86_64. Tes memuat `EngineGatewayLoader` nyata, memeriksa katalog,
memuat sample tertanam, memvalidasi dan menjalankan deskriptif, lalu memeriksa
hasil job. Tidak memakai gateway palsu; batas waktu job 120 detik.

Belum ada bridge UniFFI di tree saat ini dan runner sebelumnya tidak memiliki
KVM. Keduanya adalah gerbang eksplisit: job gagal sebelum mengklaim E2E bila
prasyarat belum ada, dan tidak menunggu 20 menit untuk emulator software yang
sebelumnya timeout. Revisi tes `e00204c` terkompilasi pada run `49819626849`; ini bukan
bukti eksekusi pada perangkat. Toolchain bridge x86_64, eksekusi emulator
serta pengukuran ANR belum diverifikasi; lulus smoke ini kelak tetap bukan bukti seluruh UI,
crash-freedom, ABI arm64 atau performa perangkat. Jangan klaim E2E hijau tanpa
run aktual. Build bridge bertanggung jawab menyediakan dependensi build dan
biner x86_64 yang sesuai untuk emulator.
