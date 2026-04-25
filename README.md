# Rust MySQL API Clean Architecture

Contoh REST API backend Rust menggunakan Axum + SQLx + MySQL dengan struktur layered architecture.

## Struktur

```txt
src/
├── main.rs
├── app.rs
├── config.rs
├── db.rs
├── routes/
│   └── user_routes.rs
├── handlers/
│   └── user_handler.rs
├── services/
│   └── user_service.rs
├── repositories/
│   └── user_repository.rs
└── models/
    └── user.rs
```

Alur:

```txt
Route -> Handler -> Service -> Repository -> Database
```

## Setup

### 1. Buat database dan tabel

Jalankan SQL berikut:

```bash
mysql -u root -p < migrations/001_create_users.sql
```

### 2. Buat file `.env`

```bash
cp .env.example .env
```

Edit sesuai konfigurasi MySQL kamu:

```env
DATABASE_URL=mysql://root:password@localhost:3306/rust_api
APP_HOST=127.0.0.1
APP_PORT=3000
```

### 3. Jalankan aplikasi

```bash
cargo run
```

Server akan jalan di:

```txt
http://127.0.0.1:3000
```

## Endpoint

### Get semua users

```bash
curl http://127.0.0.1:3000/users
```

### Get user by ID

```bash
curl http://127.0.0.1:3000/users/1
```

### Create user

```bash
curl -X POST http://127.0.0.1:3000/users \
  -H "Content-Type: application/json" \
  -d '{"name":"Budi","email":"budi@example.com"}'
```

### Update user

```bash
curl -X PUT http://127.0.0.1:3000/users/1 \
  -H "Content-Type: application/json" \
  -d '{"name":"Budi Update","email":"budi.update@example.com"}'
```

### Delete user

```bash
curl -X DELETE http://127.0.0.1:3000/users/1
```

## Catatan

Karena project ini memakai `sqlx::query!` dan `query_as!`, saat build SQLx akan membaca `DATABASE_URL` untuk validasi query compile-time. Pastikan database dan tabel sudah ada sebelum `cargo run`.
