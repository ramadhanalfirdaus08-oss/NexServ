NexServ

Your Android. Your Server. Your Cloud.

NexServ adalah proyek open-source yang bertujuan mengubah perangkat Android menjadi personal cloud server menggunakan Termux dan Rust.

Dengan NexServ, perangkat Android berpotensi menjadi server pribadi untuk mengelola file, foto, penyimpanan, perangkat yang terhubung, dan berbagai layanan lainnya melalui dashboard web.

Proyek ini dikembangkan dengan fokus pada efisiensi resource, keamanan, performa, dan kompatibilitas perangkat Android.

---

🖥️ Preview Dashboard

«Tampilan dashboard NexServ.»

"NexServ Dashboard" (assets/dashboard.png)

File Manager| Photo Gallery
"File Manager" (assets/files.png)| "Photo Gallery" (assets/photos.png)

Device Manager
"Device Manager" (assets/devices.png)

---

✨ Fitur Utama

Berikut fitur yang direncanakan dan dikembangkan dalam NexServ:

- Dashboard — Memantau status server melalui antarmuka web.
- File Manager — Mengelola file dan folder.
- Photo Gallery — Mengelola koleksi foto.
- Storage Monitoring — Memantau penggunaan penyimpanan.
- Device Management — Melihat perangkat yang terhubung.
- System Monitoring — Memantau penggunaan resource perangkat.
- Database Management — Rencana pengelolaan layanan database.
- Remote Access — Rencana akses server dari luar jaringan lokal.

«Catatan: Tidak semua fitur sudah berfungsi. Fitur yang belum selesai masih dalam pengembangan.»

---

🛠️ Teknologi

Teknologi| Kegunaan
Rust| Backend utama
Axum| Web framework backend
Tokio| Asynchronous runtime
SQLite| Database internal
Next.js| Dashboard frontend
React| UI components
TypeScript| Type-safe development
Tailwind CSS| Styling dashboard
Termux| Runtime pada Android

---

📱 Target Platform

- Android 8.0 atau lebih baru sebagai target awal.
- Termux tanpa membutuhkan akses root.
- Perangkat dengan arsitektur yang didukung oleh build NexServ.

Kompatibilitas tetap bergantung pada versi Android, arsitektur CPU, ketersediaan paket, dan kapasitas perangkat.

---

🗺️ Roadmap

- [x] Konsep dan identitas proyek NexServ
- [x] Pengembangan awal dashboard frontend
- [x] Inisialisasi repository GitHub
- [ ] Implementasi Rust backend
- [ ] Integrasi dashboard dengan backend
- [ ] Database internal SQLite
- [ ] File management
- [ ] Photo management
- [ ] System monitoring
- [ ] Authentication dan keamanan API
- [ ] Integrasi Termux
- [ ] Pengujian pada perangkat Android
- [ ] Remote access
- [ ] Database service management
- [ ] Dokumentasi dan installer

---

🔐 Keamanan

NexServ dirancang dengan memperhatikan keamanan sejak tahap pengembangan.

Beberapa fokus keamanan:

- Tidak membutuhkan root.
- Password harus disimpan menggunakan hashing yang aman.
- API dilindungi sistem autentikasi.
- Validasi akses file dan direktori.
- Akses jaringan eksternal tidak diaktifkan secara default.

---

📦 Status Proyek

<code>Early Development</code>

NexServ masih dalam tahap pengembangan aktif. Struktur proyek, backend, integrasi Android, dan berbagai fitur utama masih terus dikerjakan.

Kontribusi, saran, dan laporan bug sangat terbuka.

---

🤝 Kontribusi

Kontribusi dari komunitas sangat diterima.

Jika ingin membantu pengembangan NexServ:

1. Fork repository ini.
2. Buat branch baru untuk perubahan.
3. Lakukan perubahan dan pengujian.
4. Kirim Pull Request.

Untuk laporan bug atau usulan fitur, silakan buat GitHub Issue.

---

📄 Lisensi

Proyek ini menggunakan lisensi yang akan ditentukan pada file "LICENSE".

---

<p align="center">
  <b>NexServ</b><br>
  Your Android. Your Server. Your Cloud.
</p>
