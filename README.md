# MintLive

[Unduh installer MintLive 1.3.0](https://github.com/Tbktekno/live-wallpaper/raw/refs/heads/main/mintlive_1.3.0_amd64.deb)

Paket amd64 untuk Linux Mint Cinnamon X11 dengan glibc 2.39+. Jalankan dari folder unduhan.

    sudo apt install ./mintlive_1.3.0_amd64.deb

## Video default

1. Buka **Pengaturan MintLive** dari menu aplikasi atau jalankan `mintlive --settings`.
2. Klik **Pilih video…** dan pilih video lokal.
3. Biarkan **Putar otomatis saat MintLive dibuka** dicentang. Pilih **Simpan & putar** untuk langsung menampilkan wallpaper atau **Simpan** untuk pembukaan berikutnya.

Saat MintLive belum aktif, membukanya langsung memutar video default.
Jika belum ada pilihan atau file dipindahkan, MintLive membuka pengaturan.
Saat wallpaper aktif, membuka MintLive kembali menampilkan kontrol.

Lepas centang untuk **Putar sekali** tanpa mengubah default. **Hapus default**
menghapus pilihan tanpa menghapus video atau menghentikan pemutaran.
MintLive menyimpan lokasi file di `~/.config/mintlive/default-video` atau
di bawah `$XDG_CONFIG_HOME`. Aplikasi tidak otomatis dijalankan saat login.
Panel GTK ditutup sebelum pemutaran baru dimulai.

## Kontrol
Pemutar berjalan selama sesi ini. Dari terminal, gunakan perintah berikut.

    mintlive "$HOME/Videos/wallpaper.mp4"
    mintlive --pause
    mintlive --stop

Gunakan terminal lain untuk kontrol. Ulangi --pause untuk melanjutkan.
Untuk menghapus, hentikan lalu jalankan sudo apt remove mintlive.

Video diulang tanpa suara dan dipotong agar memenuhi area gabungan monitor.
Mulai ulang setelah resolusi berubah. Jika desktop lain menutupi video dengan
lapisan buram, wallpaper mungkin tidak terlihat. Wayland tidak didukung.
Jika jendela aktif berstatus layar penuh atau dimaksimalkan pada kedua sumbu,
video dijeda otomatis dalam sekitar satu detik. Saat status itu hilang,
video dilanjutkan kecuali Anda menjedanya sendiri. Deteksi ini dirancang
untuk satu monitor dan tidak menghitung area yang tertutup beberapa jendela.

## Target 50–60 FPS pada Intel HD 620

Untuk panel 1366×768 60 Hz gunakan H.264 8-bit 4:2:0, 1280×720 pada
59,94 atau 60 FPS asli. Pilih versi 720p jika tersedia. Video 24/30 FPS
tetap pada laju aslinya. Interpolasi dan debanding dinonaktifkan. Penskalaan
bilinear mengurangi kerja GPU dengan kemungkinan gambar sedikit lebih lembut.
MintLive mencoba VA-API langsung, lalu VA-API dengan penyalinan, kemudian
dekode CPU. Jika /dev/dri tidak ada, keluaran X11 menghindari OpenGL software.

Untuk menguji, tunggu video mulai lalu gunakan terminal kecil yang tidak
dimaksimalkan. Biarkan wallpaper terlihat selama pengukuran.

    mintlive --stats

HW vaapi menunjukkan dekode perangkat keras. HW vaapi-copy menambah proses
penyalinan. HW no berarti dekode CPU. Periksa codec dan driver dengan
`vainfo` jika H.264 8-bit tetap memakai CPU. Statistik hanya aktif selama
10 detik. Untuk keluaran gpu, XDamage memperkirakan frekuensi pembaruan
jendela sebelum komposisi. Pembaruan dapat bergabung atau terhitung lebih
dari sekali. Angka ini tidak menjamin FPS fisik monitor. Perhatikan juga
drop mpv dan variasi tiap detik. Ulangi saat tersambung listrik dan saat
menggunakan baterai. CPU dan RSS mencakup MintLive serta mpv, tanpa biaya
kompositor dan GPU. Memori bersama dapat terhitung dua kali.

## Kompilasi lokal

    sudo apt install cargo mpv zenity libx11-6 libxext6 python3 python3-gi gir1.2-gtk-3.0 libxdamage1
    cargo build --release
    ./target/release/mintlive

Gunakan Rust 1.85 atau lebih baru pada Linux x86_64. Tanpa crate tambahan.

## Pemulihan dan keamanan di versi 1.3.0

Jika versi lama masih berjalan, tekan Ctrl+Alt+T dan jalankan `mintlive --stop`.
Jika terminal tertutup video, gunakan Alt+F2 dan ketik perintah yang sama.
Setelah itu pasang pembaruan dan jalankan MintLive lagi.

Tekan **Ctrl+Alt+Shift+Q** untuk menghentikan versi 1.3.0 tanpa membuka terminal.
Pintasan aktif selama wallpaper berjalan. MintLive menolak pemutaran jika
pintasan tidak tersedia atau pengelola jendela gagal menempatkan jendela uji
1×1 di posisi terbawah. MintLive memeriksa kembali posisi selama pemutaran.
Perintah berhenti terhubung langsung ke MintLive sehingga tetap berfungsi
jika mpv tidak merespons. Perintah jeda masih memerlukan mpv.

Uji regresi X11 membutuhkan Xvfb, xauth, dbus, Xfwm4, xmessage, xprop,
xwininfo, ffmpeg dan mpv. Jalankan setelah kompilasi di layar virtual.

    timeout 20 xvfb-run -a dbus-run-session -- bash tests/x11.sh
