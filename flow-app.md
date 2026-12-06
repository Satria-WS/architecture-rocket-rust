# Flow Aplikasi untuk Pemula

Dokumen ini menjelaskan cara kerja aplikasi dari awal sampai data tersimpan. Mulai dari urutan ini ketika mempelajari proyek.

## Gambaran Besar

Aplikasi menerima permintaan HTTP, memproses permintaan, membaca atau menyimpan data ke SQLite, lalu mengirim JSON sebagai jawaban.

```text
Client
  |
  | HTTP Request
  v
 Route Rocket
  |
  v
Handler
  |
  v
Service
  |
  v
Repository
  |
  v
SQLite Database
  |
  v
JSON Response
```

Setiap bagian memiliki tugas yang jelas:

| Bagian | Tugas |
| --- | --- |
| Route | Menentukan URL dan HTTP method |
| Handler | Membaca request dan melakukan validasi HTTP |
| Service | Menjalankan aturan bisnis |
| Repository | Berkomunikasi dengan database |
| Model | Membentuk struktur data |

## Urutan Membaca Kode

Untuk pemula, baca file dalam urutan berikut.

### 1. Mulai dari konfigurasi dan alur aplikasi

Baca:

1. `src/main.rs`
2. `src/lib.rs`
3. `.env.example`

Di `src/main.rs`, aplikasi:

- Membaca pengaturan dari `.env`.
- Membuka koneksi SQLite.
- Menjalankan migration database.
- Mengatur alamat dan port Rocket.
- Menjalankan server.

Di `src/lib.rs`, aplikasi:

- Membuat instance Rocket.
- Menyimpan `AppState`, yaitu database pool dan JWT secret.
- Memasang route health, auth, dan user.
- Memasang catcher untuk jawaban JSON saat terjadi error.

### 2. Pelajari bentuk jawaban API

Baca:

1. `src/common/api_response.rs`
2. `src/common/errors.rs`
3. `src/common/catchers.rs`

Poin penting:

- Response sukses atau error menggunakan format JSON yang konsisten.
- Response sukses memiliki `success`, `message`, dan `data`.
- Response error memiliki `success`, `message`, dan `data: null`.
- Status seperti `400`, `401`, `404`, `409`, dan `422` memiliki makna khusus.

### 3. Ikuti satu request dari awal sampai database

Alur register adalah contoh terbaik untuk pemula:

```text
POST /api/v1/auth/register
```

Baca file auth dalam urutan ini:

1. `src/features/auth/routes.rs`
2. `src/features/auth/handler.rs`
3. `src/features/auth/dto.rs`
4. `src/features/auth/service.rs`
5. `src/features/auth/repository.rs`
6. `src/features/auth/model.rs`

Alurnya:

1. `routes.rs` menerima permintaan pada route `/register`.
2. `handler.rs` mengubah JSON menjadi objek Rust.
3. `dto.rs` mendefinisikan data yang diterima: nama, email, dan password.
4. Handler memvalidasi panjang nama, format email, dan panjang password.
5. `service.rs` mengubah email menjadi lowercase dan menghapus spasi.
6. Service membuat UUID dan mengubah password menjadi password hash dengan Argon2.
7. `repository.rs` menjalankan SQL `INSERT INTO users`.
8. Repository membaca user yang baru dibuat.
9. Service membuat JWT yang berlaku satu jam.
10. Handler mengembalikan JSON sukses beserta token dan data user yang aman.

### 4. Pelajari login

Baca:

- `src/features/auth/routes.rs`
- `src/features/auth/handler.rs`
- `src/features/auth/service.rs`
- `src/features/auth/repository.rs`

Alurnya:

```text
POST /api/v1/auth/login
  -> Validasi email dan password
  -> Cari user berdasarkan email
  -> Bandingkan password dengan password hash
  -> Buat JWT baru
  -> Kirim token dan data user
```

Jika email atau password salah, aplikasi mengembalikan `401 Unauthorized`.

### 5. Pelajari protected route

Endpoint `/api/v1/auth/me` membutuhkan header:

```text
Authorization: Bearer <access_token>
```

Baca:

1. `src/middleware/auth.rs`
2. `src/features/auth/routes.rs`
3. `src/features/auth/handler.rs`
4. `src/features/auth/service.rs`
5. `src/features/auth/repository.rs`

Alurnya:

```text
Client mengirim Bearer token
  -> AuthUser membaca header Authorization
  -> verify_token() memvalidasi JWT
  -> JWT claim berisi user ID
  -> AuthUser membawa user ID ke handler
  -> Service mencari user berdasarkan ID
  -> Repository membaca database
  -> API mengirim profile user
```

### 6. Pelajari public user lookup

Baca urutan berikut:

1. `src/features/users/routes.rs`
2. `src/features/users/handler.rs`
3. `src/features/users/service.rs`
4. `src/features/users/repository.rs`
5. `src/features/users/model.rs`

Alurnya:

```text
GET /users/user/<id>
  -> Route menerima ID
  -> Handler memanggil service
  -> Service mengecek format UUID
  -> Repository mencari ID dan nama user
  -> API mengirim data atau 404 Not Found
```

Endpoint ini hanya mengembalikan `id` dan `name`, bukan password hash atau data sensitif.

## Flow Lengkap Register

Contoh request:

```json
{
  "name": "Ada Lovelace",
  "email": "Ada@example.com",
  "password": "correct horse battery staple"
}
```

Alur internal:

1. Rocket menerima request di `POST /api/v1/auth/register`.
2. Route memanggil handler register.
3. Handler memvalidasi nama, email, dan password.
4. Service membersihkan nama dan mengubah email menjadi lowercase.
5. Service menghasilkan UUID untuk user baru.
6. Password diubah menjadi password hash Argon2.
7. Repository menyimpan ID, nama, email, dan password hash.
8. Repository membaca user yang baru dibuat.
9. Service membuat JWT dengan user ID dan waktu kedaluwarsa.
10. API mengembalikan status `201 Created`, access token, dan public user model.

## Flow Database

Database dibuat dan migration dijalankan saat aplikasi dimulai.

Bagian penting:

- `src/config/db.rs` membuka pool koneksi SQLite.
- `foreign_keys(true)` mengaktifkan aturan foreign key.
- `sqlx::migrate!("./migrations")` menjalankan file migration.
- `migrations/0001_create_users.sql` membuat tabel `users`.

Tabel `users` menyimpan:

- ID
- Nama
- Email
- Password hash
- Role
- Waktu dibuat
- Waktu diperbarui

Email dibuat unik sehingga satu email tidak boleh dipakai oleh dua akun.

## Flow Error

Saat service atau repository mengembalikan `AppError`, aplikasi menentukan HTTP status.

| Kondisi | Status |
| --- | --- |
| Data request tidak valid | `422 Unprocessable Entity` |
| UUID tidak valid | `400 Bad Request` |
| Token tidak ada atau tidak valid | `401 Unauthorized` |
| User tidak ditemukan | `404 Not Found` |
| Email sudah terdaftar | `409 Conflict` |
| Kesalahan database atau server | `500 Internal Server Error` |

Password yang salah dan email yang salah sengaja menghasilkan pesan login yang sama agar pelaku tidak mudah mengetahui akun mana yang ada.

## Cara Menjalankan dan Menguji

Persiapkan environment:

```powershell
Copy-Item .env.example .env
cargo run
```

Periksa health endpoint:

```text
http://127.0.0.1:8080/api/v1/health
```

Jalankan semua test:

```powershell
cargo test
```

Jalankan satu test register/login:

```powershell
cargo test register_login_and_protected_profile_work
```

Jalankan test validasi dan autentikasi:

```powershell
cargo test validation_and_auth_errors_use_json_responses
```

Test menggunakan database SQLite in-memory. Jadi test tidak bergantung pada database `.env` lokal.

## Praktik Terbaik untuk Pengembangan Berikutnya

Saat menambah fitur baru, ikuti pola yang sudah ada:

1. Buat route di `routes.rs`.
2. Masukkan HTTP validation dan pemanggilan service di `handler.rs`.
3. Simpan aturan bisnis dan proses data di `service.rs`.
4. Simpan query SQL di `repository.rs`.
5. Pisahkan data request pada `dto.rs`.
6. Pisahkan data database atau response pada `model.rs`.
7. Gunakan `crate::common::Result<T>` untuk operasi yang dapat menghasilkan `AppError`.
8. Gunakan SQL parameter seperti `?` atau `?1`.
9. Jangan menulis SQL langsung di handler atau route.
10. Jangan mengembalikan `password_hash` ke API.
11. Tambahkan migration untuk perubahan tabel database.

Untuk satu feature baru, susunan modul sebaiknya mengikuti:

```text
src/features/nama_feature/
  dto.rs
  model.rs
  repository.rs
  service.rs
  handler.rs
  routes.rs
  mod.rs
```