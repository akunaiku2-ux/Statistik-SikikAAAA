# APP → CORE: kontrak interoperabilitas model dan proyek

Issue: [#55](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/55). Status: permintaan non-blocking, belum tersedia.

Sketsa APP hanya data visual lokal dan bukan proyek engine atau model SEM. Pada sumber CORE yang diperiksa, `model_import` (`splsm`/`wf1`) dan `project_save`/`project_open` mengembalikan `E_METHOD_NOT_IMPLEMENTED`. APP tidak mengaktifkan aksi tersebut atau menyajikan hasil palsu.

Mohon kontrak versi dan sinyal kemampuan yang diuji untuk bentuk `request.model` serta validasi ID/keterkaitan dataset, respons `model_import`, semantik file dan respons `project_save`/`project_open`, batas ukuran/keamanan arsip tak tepercaya, atomisitas, revisi, error, dan kompatibilitas. Fixture dan tes host perlu mencakup round-trip, dataset berubah, input/arsip rusak atau terlalu besar, dan kegagalan tanpa mutasi. Bukti host tidak menggantikan JNI atau perangkat Android. APP tetap melanjutkan fitur lokal tanpa menunggu atau menganggap metode tersedia.
