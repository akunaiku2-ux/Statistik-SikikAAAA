# storytold / ArtCraft — telaah A0

- **Organisasi:** halaman organisasi [storytold](https://github.com/storytold) dan repositori publik `storytold/artcraft` dibaca melalui GitHub API.
- **Snapshot:** `storytold/artcraft` commit `0fa1ff705541b2f0b7b0e321cee18609b40ddaf7`; metadata GitHub menyatakan Apache-2.0 dan repository membawa `LICENSE-APACHE`, `LICENSE-MIT` serta `NOTICE`. Periksa notice/aset individual sebelum penggunaan; StatForge tidak menyalin apa pun.
- **Dibaca:** `README.md`, `artcraft-native/README.md`, `artcraft-native/src/theme.rs`, `artcraft-native/src/ui/{widgets.rs,toast.rs,window.rs}`. Repo menggambarkan ArtCraft sebagai aplikasi desktop egui/Tauri/Rust; ini bukan contoh Compose/Android.

## Temuan per aspek

- **Organisasi/produk:** katalog storyteller berisi alat kreatif yang memiliki kepribadian per produk; halaman/project README menempatkan ArtCraft sebagai tool lokal/desktop. Ini mendukung gagasan workspace StatForge yang berorientasi tugas, bukan katalog metode seperti tombol-tombol seragam.
- **Tema/tipografi/bentuk:** `theme.rs` memisahkan background, panel, controls, chrome, sunken, ink, muted, line dan accent. README menjelaskan font display/body/mono serta geometri kontrol ringkas. `widgets.rs` membedakan HUD label, section label, badge, toolbar pill dan popover. StatForge mengadopsi hirarki/peran semantik saja; tidak mengadopsi font, nilai warna, ukuran atau gaya brutalist.
- **Komponen/status:** `toast.rs` memiliki status sukses/error terpisah, dismiss interaktif dan expiry; README memisahkan feed pending/progress dari failed state dan menjelaskan sebab kegagalan. `window.rs`/README menunjukkan shell workspace/sidebar/header/panel di aplikasi desktop. Ini inspirasi agar diagnostics/status selalu tampak sebagai state berbeda, bukan bukti APP telah mengaudit semua error.
- **Motion/navigasi/adaptasi/empty:** sumber yang ditelaah adalah desktop egui; tidak menyediakan Material 3, TalkBack semantics Android, WindowSizeClass, NavigationRail, spring system Compose atau pola Android empty/loading. Kekosongan ini eksplisit, bukan diisi dugaan.

## Batas penggunaan

Lisensi projektual MIT/Apache-2.0 berlaku dengan ketentuan dan `NOTICE`; sumber/asset pihak ketiga dapat mempunyai lisensi tersendiri. Tidak menyalin kode, mereproduksi visual desktop, font, ikon atau aset. Inspirasi StatForge dibatasi pada hirarki editorial alat dan pembedaan state.
