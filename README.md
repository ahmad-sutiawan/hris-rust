# HRIS Attendance System (Rust + Flutter + Docker)

Sistem HRIS modern dan *scalable* berbasis **Rust (Axum + SQLx + PostgreSQL + Redis + MinIO)** untuk backend yang dibungkus **Docker**, dan **Flutter (Riverpod + Google ML Kit Face Detection + Geolocator)** untuk aplikasi mobile.

## Fitur Utama (Fase 1)
1. **Clock In / Clock Out Canggih**:
   - Deteksi wajah *real-time* (tepat 1 wajah, mata terbuka).
   - **Verifikasi Senyum (*Smile Liveness*)** dengan auto-capture & skor liveness tervalidasi ganda di server Rust.
   - **Validasi Lokasi & Radius Kantor** (Haversine *server-side* & *client-side*, anti Fake GPS / Mock Location).
   - Penyimpanan foto selfie bukti absensi di **MinIO (S3-compatible)**.
2. **Pengajuan Cuti (*Leave Management*)**:
   - Saldo cuti per jenis (Cuti Tahunan, Sakit, Izin Khusus, Unpaid).
   - Pengajuan cuti dengan lampiran, *half-day*, validasi kuota & overlap tanggal.
   - Pembatalan cuti & tab **Persetujuan Tim** untuk Manager/HR Admin.
3. **Direktori Karyawan (Ala Talenta Mobile)**:
   - Pencarian *real-time*, filter departemen, status hadir hari ini, detail rekan kerja, serta aksi cepat Telepon / WhatsApp / Email.
4. **Detail Personal Pribadi**:
   - Informasi pribadi & kepegawaian lengkap, edit data pribadi, ganti foto profil, dan ganti password.

---

## Cara Menjalankan Backend (Docker)

```bash
cp .env.example .env
docker compose up -d --build
```

- **Web Admin Panel HRD**: `http://localhost:3000` (Login: `hr@hris.local` / `password123`)
- **Rust API**: `http://localhost:8080`
- **Health Check**: `http://localhost:8080/health`
- **Swagger / OpenAPI Docs**: `http://localhost:8080/swagger-ui`
- **MinIO Console**: `http://localhost:9001` (`minioadmin` / `minioadmin123`)

### Akun Demo (Password: `password123`)
| Role | Email | NIK |
| :--- | :--- | :--- |
| Karyawan | `employee@hris.local` | `EMP-003` |
| Manager | `manager@hris.local` | `EMP-002` |
| HR Admin | `hr@hris.local` | `EMP-001` |

---

## Cara Menjalankan Aplikasi Mobile (Flutter)

```bash
cd mobile
flutter pub get

# Android Emulator (default ke http://10.0.2.2:8080)
flutter run

# Perangkat fisik Android / iOS (ganti IP dengan IP lokal laptop Anda)
flutter run --dart-define=API_BASE_URL=http://192.168.1.10:8080
```
