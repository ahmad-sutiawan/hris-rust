# HRIS Enterprise Attendance System (Rust + Flutter + React Admin + Docker)

Sistem HRIS modern, cepat, dan *scalable* berbasis **Rust (Axum + SQLx)**, **Web Admin Panel HRD (React + Vite + Tailwind + Nginx)**, dan **Aplikasi Mobile (Flutter + Google ML Kit Active Face Liveness + Geolocator)**.

Database saat ini menggunakan **SQLite WAL Mode** dengan sintaks ANSI SQL portabel yang siap dipindahkan ke **MySQL 8**, serta penyimpanan file upload di volume lokal `/uploads` — sehingga seluruh stack Web & Backend berjalan ringan hanya dengan **2 container Docker (`api` + `web`)**.

---

## Fitur Utama

1. **Keamanan & Absensi Anti-Manipulasi**:
   - **Active Biometric Liveness**: Kedipan mata / gerakan kepala + verifikasi senyum + 1 wajah.
   - **Anti-Fake GPS & Anti-Root/Jailbreak**: Deteksi `isMocked` & perangkat root/jailbreak.
   - **Geofencing Multi-Lokasi**: Validasi jarak **Haversine** di server Rust untuk Kantor Pusat, Cabang, dan Proyek.
   - **Device Binding & Rate Limiting**: Penguncian 1 akun ke 1 perangkat fisik, Argon2id password & PIN hashing, validasi *magic-bytes* file upload, serta rate-limiter anti brute-force.
   - **Mode Offline Terenkripsi**: Antrean lokal terenkripsi (`FlutterSecureStorage`) + auto-sync saat online.
2. **Manajemen Waktu**: Live attendance log + durasi kerja, koreksi absensi (*attendance correction*), jadwal shift bulanan, tukar shift, cuti & izin, serta lembur (*overtime*).
3. **Keuangan & Benefit**: Slip Gaji Digital (*e-Payslip*) ber-PIN Argon2 + **unduh PDF**, reimbursement struk kamera, dan simulasi pinjaman karyawan.
4. **Kinerja & Operasional**: Kunjungan klien (*client visit* + foto + GPS), pantauan & update capaian KPI, direktori karyawan ala Talenta, dan pengumuman HRD.
5. **Manager Self-Service & HRD Web Admin Portal**: Live Team Monitoring, Unified Approval Center (6 kategori), CRUD Karyawan + Reset Device Binding, Geofencing 1-Klik GPS Browser, Generate Payroll, dan Export Laporan Absensi CSV.

---

## Cara Menjalankan Web Admin + Backend (Docker)

```bash
cp -n .env.example .env
docker compose up -d --build
```

- **Web Admin Panel HRD**: http://localhost:3000
- **Rust API**: http://localhost:8080
- **Health Check**: http://localhost:8080/health
- **Swagger / OpenAPI Docs**: http://localhost:8080/swagger-ui

### Akun Demo (Password: `password123` | PIN Slip Gaji: `123456`)
| Role | Email | NIK |
| :--- | :--- | :--- |
| HR Admin | `hr@hris.local` | `EMP-001` |
| Manager | `manager@hris.local` | `EMP-002` |
| Karyawan | `employee@hris.local` | `EMP-003` |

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
