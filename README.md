# MintLive

[Unduh installer MintLive 1.0.0](https://github.com/Tbktekno/live-wallpaper/raw/refs/heads/main/mintlive_1.0.0_amd64.deb)

Paket amd64 untuk Linux Mint 22.x Cinnamon X11. Jalankan dari folder unduhan.

    sudo apt install ./mintlive_1.0.0_amd64.deb

Buka MintLive dari menu dan pilih video lokal. Buka kembali untuk mengganti video.
Pemutar berjalan selama sesi ini. Dari terminal, gunakan perintah berikut.

    mintlive "$HOME/Videos/wallpaper.mp4"
    mintlive --pause
    mintlive --stop

Gunakan terminal lain untuk kontrol. Ulangi --pause untuk melanjutkan.
Untuk menghapus, hentikan lalu jalankan sudo apt remove mintlive.

Video diulang tanpa suara dan dipotong agar memenuhi area gabungan monitor.
Mulai ulang setelah resolusi berubah. Jika desktop lain menutupi video dengan
lapisan buram, wallpaper mungkin tidak terlihat. Wayland tidak didukung.
Pemutaran tetap berlangsung saat tertutup aplikasi. Untuk menghemat daya,
jeda saat tidak digunakan dan pilih H.264 720p 24 fps dengan durasi pendek.
Akselerasi bergantung pada codec dan driver.

## Kompilasi lokal

    sudo apt install cargo mpv zenity libx11-6 libxext6
    cargo build --release
    ./target/release/mintlive

Gunakan Rust 1.85 atau lebih baru pada Linux x86_64. Tanpa crate tambahan.
