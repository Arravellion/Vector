# Relay 0.2.3

Pengelola clipboard lokal untuk Windows 10/11 x64. Implementasi Rust dan Win32/GDI berdasarkan fungsi VaultClip karya awmhathif (MIT). Panel gelap memakai aksen kuning #FFF700, garis diagonal, dan indeks monospasi. Tidak memerlukan layanan latar terpisah, WebView, atau .NET.

## Perbarui dari 0.1.0 hingga 0.2.2

Keluar dari Relay lama lewat F2 → Tentang → Keluar dari Relay sebelum mengganti executable. Sematan versi lama dibaca langsung dari pins.bin. Riwayat biasa hilang saat keluar. Pilih folder tetap sebelum mengaktifkan startup. Jika memindahkan executable, matikan startup dahulu dan aktifkan lagi dari lokasi baru.

## Navigasi panel

Pause menghentikan pencatatan Relay sampai Resume dipilih. Tab Pinned hanya menampilkan sematan. Pilih Pin atau Unpin untuk mengubah status item. Tanda × pada baris menghapus item, sedangkan × di header menyembunyikan panel. Buka Settings melalui F2.

Garis kuning menunjukkan fokus keyboard. Latar abu-abu menandai target mouse. Tombol hapus berubah merah saat ditunjuk. Klik dibatalkan jika tombol mouse dilepas di luar target awal. Relay memakai notifikasi Windows saat kursor keluar tanpa timer hover. Panel hanya menggambar ulang area yang berubah saat hover.

Uji manual pada skala Windows 100%, 125% dan 150%. Arahkan kursor dari Pin ke × lalu keluar panel, geser judul, coba lepas klik di celah, dan pastikan navigasi keyboard tetap berfungsi. Pratinjau menggunakan data simulasi dan font pengganti.

## Ganti Win + V

1. Buka Relay. Tekan F2 dan pilih Umum → Ganti Win + V. Nilai awal Nonaktif, termasuk saat memperbarui dari 0.2.0. Klik baris pertama sekali untuk mengaktifkan.
2. Tutup pengaturan dan panel dengan Esc dua kali. Di aplikasi tujuan, tekan Win + V. Ctrl + Alt + V atau pintasan global yang dipilih tetap berfungsi.
3. Matikan opsi atau pilih F2 → Tentang → Keluar dari Relay untuk mengembalikan Win + V ke Windows. Opsi aktif yang tersimpan diterapkan lagi saat Relay berjalan. Aktifkan Mulai bersama Windows bila diinginkan.

Relay tidak mengubah pengaturan riwayat Windows, registry shortcut, atau proses Explorer. Riwayat Windows bisa tetap merekam salinan secara terpisah. Baris Clipboard Windows membuka pengaturan sistem. Jangan aktifkan pemetaan Win + V lain bersamaan.

Saat opsi aktif, thread khusus menunggu pesan Windows tanpa polling. Hook WH_KEYBOARD_LL hanya memproses transisi tombol V fisik. Tidak ada pencatatan ketikan. Kode mengabaikan input sintetis, melewatkan kombinasi dengan Ctrl, Shift atau Alt, dan menahan pengulangan hingga V dilepas. Seperti VaultClip, Relay mengirim pasangan tombol virtual 0xE8 untuk menghindari terbukanya Start. Setelah pesan berhasil masuk antrean Relay, tombol V tidak diteruskan ke Windows, termasuk saat pengiriman 0xE8 gagal. Jika pesan gagal masuk antrean, pintasan diteruskan ke Windows. Aplikasi dengan hak akses lebih tinggi atau alat pemetaan lain dapat memengaruhi hasil.

Uji manual di Windows dengan Notepad. Periksa Win kiri dan kanan, tahan V, lepaskan Win sebelum V, lalu coba Ctrl + V, Win saja, serta Win + E. Pastikan hanya satu panel muncul, Start tidak muncul setelah kombinasi, pilihan tersimpan saat diluncurkan kembali, dan Win + V bawaan kembali setelah keluar. Bandingkan Measure-Relay.ps1 dengan opsi aktif dan nonaktif.

## Posisi dan pengaturan

Seret area RELAY atau ruang kosong di antara logo dan Pause. Setelah dilepas, panel menyimpan koordinat dan memakai mode Terakhir. Tekan F2 atau klik Settings, lalu Tampilan untuk memilih Dekat kursor atau Tengah layar. Atur ulang posisi menempatkan panel di tengah monitor aktif. Jika monitor dilepas, koordinat dibatasi ke area kerja yang tersedia. Panel tetap berukuran 460 × 540 unit logis.

Klik baris untuk mengganti pilihan. Tab atau panah horizontal berpindah kategori, ↑ dan ↓ memilih baris, Enter mengubah opsi, Esc kembali. Pengaturan langsung tersimpan di %LOCALAPPDATA%\RelayClip\settings.dat.

- Umum — empat pilihan pintasan global, tempel otomatis, startup latar belakang melalui Run akun pengguna, bunyi sistem, jeda, dan tautan ke pengaturan clipboard Windows. Pintasan yang sudah dipakai akan dilewati saat mengganti pilihan.
- Privasi — samarkan pratinjau tertentu, pilih format yang direkam, edit exclude.txt (UTF-8, satu nama executable per baris, simpan lalu aktifkan kembali Relay), bersihkan item biasa atau semua item aktif. Penyaringan bergantung pada identifikasi aplikasi sumber. Masking tidak mencegah perekaman atau penempelan.
- Data — 10/20/25 item, 4/8/16 MiB, batas tiap salinan 1/4/8/16 MiB, kedaluwarsa setelah 15 menit, 1 jam, 12 jam, atau tidak pernah. Batas terkecil berlaku. Pilihan yang mengorbankan sematan dilewati.
- Cadangan lokal — simpan sematan terenkripsi ke pins.backup dalam folder data. Pemulihan mengganti seluruh riwayat aktif. Gunakan akun Windows yang sama di komputer yang sama. Cadangan tetap ada setelah Hapus semua item. Hapus juga file cadangan bila diperlukan.
- Tampilan — posisi, perilaku saat fokus berpindah, selalu di atas, sampel RAM dan miniatur. Dua opsi fokus dan selalu di atas dapat diatur terpisah. Pengaturan tetap terbuka saat fokus berpindah.
- Tentang — versi, ukuran data, sampel memori, folder dan keluar. Pratinjau adalah simulasi dengan data contoh. Nilai RAM pada gambar bukan pengukuran.

## Pakai

1. Ekstrak ZIP lalu buka Relay.exe. Program portabel ini belum ditandatangani. Tutup panel dengan Esc. Relay tetap berjalan tanpa ikon tray. Jalankan Relay.exe lagi untuk membuka panel.
2. Salin teks atau gambar. Pada aplikasi tujuan, tekan Ctrl+Alt+V. Win+V juga tersedia jika diaktifkan. Jika pintasan dipakai aplikasi lain, jalankan Relay.exe --settings untuk mengubahnya.
3. Ketik untuk mencari. Pilih menggunakan panah, roda mouse, Home atau End. Klik isi baris atau tekan Enter untuk menempel. Jika fokus gagal kembali atau aplikasi tujuan berjalan sebagai administrator, tempel manual dengan Ctrl+V.
4. Klik Pause untuk menjeda. Untuk keluar, tekan F2 → Tentang → Keluar dari Relay atau jalankan Relay.exe --quit. Untuk menghapus aplikasi, matikan opsi mulai bersama Windows, keluar lalu hapus folder program. Sematan disimpan terpisah.

| Tombol | Aksi |
|---|---|
| Ctrl+C | Salin item tanpa menempel |
| Ctrl+P | Semat atau lepas |
| Tab | Ganti antara riwayat dan sematan |
| Ctrl+L | Kosongkan pencarian |
| Delete atau × pada baris | Hapus item langsung, termasuk sematan |
| Hapus riwayat lalu konfirmasi | Hapus seluruh item biasa, termasuk di luar hasil pencarian |

## Batas dan privasi

- Pemantauan dimulai ketika program dibuka. Batas maksimum 25 item dan 16 MiB gabungan data mentah. Label, buffer sementara dan memori Windows di luar batas ini. Sematan penuh dapat menghalangi item baru.
- Mendukung Unicode sampai 65.536 unit UTF-16 dan DIB BI_RGB 24/32 bit dengan header 40 byte. Teks didahulukan bila kedua format tersedia. Gambar besar dan format lain dapat dilewati. Tempel menggunakan satu format sehingga format kaya hilang.
- Riwayat biasa hilang saat proses berakhir. Sematan dienkripsi melalui Windows DPAPI untuk akun aktif di %LOCALAPPDATA%\RelayClip\pins.bin. Hapus folder data saat Relay berhenti untuk membuang sematan. Arsip VaultClip lama tidak dimigrasikan.
- Relay memeriksa penanda pengecualian Windows dan sebagian nama proses pengelola sandi. Rahasia yang disalin dari sumber lain masih dapat terekam. Gunakan Jeda sebelum menyalin rahasia. Pembersihan hanya berlaku di Relay. Clipboard Windows, riwayat Win+V dan sinkronisasi sistem terpisah.
- Versi ini tidak menyertakan editor, kategori folder, pergantian tema, atau frasa sandi utama. Tidak ada penguncian panel. Pencarian memakai input keyboard langsung tanpa kontrol IME khusus.

## Verifikasi

Gunakan Rust stable Windows x64 dan MSVC Build Tools dengan Windows SDK. Jalankan dari direktori proyek.

~~~powershell
cargo test --locked
cargo build --release --locked
~~~

Hasil lokal berada di target\release\relay-clip.exe. Workflow Windows mencakup uji DPAPI. Paket portabel pengembangan dikompilasi silang dengan Rust 1.88. GitHub Actions memakai MSVC. 22 uji logika lulus di Linux. Integrasi Windows belum diuji langsung.

Uji manual dengan Notepad dan Paint. Periksa tempel teks Unicode, gambar, pencarian, Pause, dan pembersihan. Sematkan satu item, keluar dari Relay lalu buka kembali. Hanya sematan yang seharusnya tersisa.

Jalankan skrip berikut dari PowerShell ketika panel tersembunyi, lalu ulangi sambil menyalin gambar. CPU dinormalisasi terhadap jumlah prosesor logis. Puncak RAM berasal dari sampel tiap detik.

~~~powershell
.\Measure-Relay.ps1 -Seconds 30
~~~


## Uji posisi Windows

Seret panel ke monitor kedua, lepaskan, tekan Esc lalu buka ulang. Keluar dan mulai lagi untuk mengecek persistensi. Lepas monitor kedua dan buka panel kembali. Uji juga mode kursor, tengah layar, fokus, pemulihan cadangan dengan data contoh, serta startup saat masuk Windows. Pengujian lokal mencakup perhitungan koordinat dan serialisasi. Drag, hotkey, startup, DPAPI serta penggunaan RAM/CPU aktual masih perlu pengujian langsung di Windows.


## Kontrol tanpa tray

Jalankan Relay.exe lagi untuk membuka instance yang sudah aktif. Argumen --settings membuka Settings, --quit menghentikan Relay dan --background memulai aplikasi tersembunyi. Argumen lama --tray hanya menjadi alias --background. Startup versi lama tetap bekerja bila lokasi executable tidak berubah. Saat menjalankan pengujian, tutup VaultClip dan Relay versi lama terlebih dahulu.

Untuk memeriksa file sebelum menjalankan, bandingkan keluaran Get-FileHash .\Relay.exe -Algorithm SHA256 dengan SHA256SUMS. Binary belum ditandatangani.
