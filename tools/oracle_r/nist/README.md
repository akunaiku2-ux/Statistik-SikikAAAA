# NIST StRD Longley

`Longley.dat` adalah salinan dataset dan nilai bersertifikat NIST/ITL StRD, digunakan sebagai data uji, bukan library APK. URL primer NIST tercantum sebagai <https://www.itl.nist.gov/div898/strd/lls/data/LINKS/DATA/Longley.dat> (juga dirujuk dokumentasi publik sktime). Sandbox tidak dapat mengakses domain tersebut. Salinan diambil dari arsip statsmodels pada commit `3867293c498f3cc93265dd48f6762363ea0a7420`: <https://github.com/statsmodels/statsmodels/blob/3867293c498f3cc93265dd48f6762363ea0a7420/archive/regression/data/Longley.dat>. Belum dibandingkan byte-per-byte terhadap server primer.

`fetch_longley.sh OUTPUT` dapat mengunduh sumber primer pada lingkungan berjaringan NIST, tanpa menimpa salinan repo secara otomatis. Verifikasi asal dan hash sebelum mengganti salinan.

SHA-256 salinan saat ini: `228bbb8fe11aef555fdbfbe220231cd5e9928a248bc1c23464562dc2575aea19`.
