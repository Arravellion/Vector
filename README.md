# RELAY

**Clipboard lokal untuk Windows 10 dan 11 x64** · Rust · Win32/GDI · MIT

Cari teks dan gambar, pin item penting, lalu tempel kembali dengan keyboard. Relay berjalan tanpa ikon tray, WebView, atau layanan terpisah.

![Riwayat dan Settings Relay](docs/Panel.png)

[Semua tampilan](docs/Preview.png) · [Panduan penggunaan](docs/GUIDE.md) · [Catatan rilis](CHANGELOG.md)

*Pratinjau memakai data contoh dan font pengganti. Nilai RAM pada gambar hanya ilustrasi.*

## Mulai

1. Unduh artefak **Relay-win64** dari workflow Windows yang berhasil. Ekstrak ZIP ke folder tetap.
2. Jalankan **Relay.exe**. Tekan Esc untuk menyembunyikan panel.
3. Salin teks atau gambar, pindah ke aplikasi tujuan, lalu tekan **Ctrl + Alt + V**.
4. Ketik untuk mencari. Gunakan ↑ atau ↓ dan Enter untuk menempel.

| Kontrol | Fungsi |
|---|---|
| F2 → Umum → Ganti Win + V | Alihkan pintasan bawaan ke Relay selama proses berjalan |
| Ctrl + P / Tab | Ubah status pin / ganti tab |
| Ctrl + C / Ctrl + L | Salin item / kosongkan pencarian |
| Pause / Resume | Jeda atau lanjutkan perekaman Relay |
| Seret judul | Simpan posisi panel |
| F2 → Tentang → Keluar dari Relay | Hentikan proses dan lepaskan Win + V |

Jalankan kembali Relay.exe untuk membuka panel yang tersembunyi. Gunakan `Relay.exe --settings` untuk mengakses pengaturan atau `Relay.exe --quit` untuk keluar. `--background` memulai Relay tanpa membuka panel.

## Privasi dan batas

- Riwayat biasa berada di memori selama sesi. Sematan dan backup memakai Windows DPAPI untuk akun aktif.
- Batas maksimum 25 item dan 16 MiB data mentah. Angka tersebut bukan batas RAM proses.
- Teks Unicode dan bitmap DIB 24/32 bit didukung. Format kaya disederhanakan menjadi teks jika tersedia.
- Win + V bersifat opsional. Riwayat dan sinkronisasi Windows tetap mengikuti konfigurasi sistem. Hindari pemetaan Win + V ganda.
- Filter aplikasi dan penyamaran data sensitif memiliki keterbatasan. Gunakan Pause sebelum menyalin rahasia.

## Build lokal

Siapkan Rust stable x64 MSVC, Visual Studio Build Tools dengan C++ dan Windows SDK.

~~~powershell
cargo test --locked
cargo build --release --locked
.\target\release\relay-clip.exe
~~~

GitHub Actions menjalankan pemeriksaan format, pengujian, build dan uji proses Windows. Artefak berisi Relay.exe, panduan, lisensi, skrip pengukuran dan checksum. Workflow tidak memublikasikan rilis otomatis.

## Lisensi

Relay mengadaptasi fungsi [VaultClip](https://github.com/awmhathif/VaultClip) karya awmhathif. Lihat [MIT License](LICENSE).
