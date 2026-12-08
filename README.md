# RustPay Payment Simulator

Simulator pembayaran sederhana berbasis terminal untuk latihan Rust.
Data transaksi disimpan ke file JSON, jadi tetap ada walaupun program ditutup.

> Catatan progress belajar — 8 Desember 2026

---

## Yang Sudah Dikerjakan Hari Ini

### 1. Setup project
- Membuat project baru dengan `cargo new payment-simulator-rust`.
- Menambahkan dependency di `Cargo.toml`:
  - `serde` + `serde_json` untuk serialisasi/deserialisasi JSON.
  - `uuid` (fitur `v4` dan `serde`) untuk membuat ID transaksi unik.

### 2. Membuat model data
- `PaymentStatus` — status transaksi: `Pending`, `Paid`, `Failed`, `Expired`.
- `Customer` — data customer (nama).
- `Bank` — daftar bank: BCA, BNI, BRI, Mandiri.
- `PaymentMethod` — metode pembayaran: `Qris` atau `VirtualAccount { bank }`.
- `PaymentInstruction` — instruksi pembayaran: QR payload atau nomor VA.
- `Payment` — gabungan semua data transaksi (id, customer, amount, method, status, instruction).

Semua model diturunkan dengan `#[derive(Debug, Clone, Serialize, Deserialize)]`
supaya bisa di-print dan disimpan ke JSON.

### 3. Memisahkan gateway dengan trait
- Membuat `trait PaymentGateway` dengan method `create_instruction`.
- Implementasinya `MockPaymentGateway`:
  - QRIS menghasilkan payload `RUSTPAY://QRIS/<uuid>`.
  - Virtual Account menghasilkan nomor `8800` + 10 karakter pertama UUID.
- Tujuannya supaya nanti bisa diganti gateway asli tanpa mengubah logic utama.

### 4. Membuat `PaymentStore`
- `load()` — baca file JSON; kalau file belum ada, mulai dengan list kosong.
- `save()` — tulis data ke JSON dengan format rapi (`to_string_pretty`).
- `create_payment()` — validasi nama dan minimum pembayaran Rp1.000,
  buat instruction lewat gateway, lalu simpan.
- `update_status()` — hanya transaksi `Pending` yang boleh diubah, dan tidak
  boleh diubah kembali ke `Pending`.
- `get_payment()` dan `get_all_payments()` untuk membaca data.
- Ada rollback sederhana: kalau `save()` gagal, perubahan di memory dibatalkan
  (`pop` saat create, kembalikan status lama saat update).

### 5. Membuat aplikasi terminal
- Input interaktif dengan `std::io` dan `flush()` supaya prompt langsung tampil.
- Helper `input()` dan `input_uuid()` untuk membaca serta memvalidasi input.
- Menu `choose_payment_method()` untuk pilih QRIS atau VA + bank.
- `print_payment()` untuk menampilkan detail transaksi.
- Menu utama dengan 7 pilihan:
  1. Create Payment
  2. Simulate Payment Success
  3. Simulate Payment Failed
  4. Simulate Payment Expired
  5. Check Payment
  6. List All Payments
  7. Exit

### 6. Menulis unit test
Membuat 6 test yang semuanya **lulus** (`cargo test`):

- `reject_payment_below_minimum` — nominal di bawah Rp1.000 ditolak.
- `create_payment_with_uuid` — transaksi baru mendapat UUID valid.
- `payment_can_only_be_updated_once` — status final tidak bisa diubah lagi.
- `payment_is_persisted_to_json` — data tetap ada setelah di-load ulang.
- `virtual_account_instruction_is_created` — VA berhasil dibuat.
- `expired_payment_cannot_be_paid_again` — transaksi expired tidak bisa dibayar.

Test memakai file temporary dengan UUID unik, lalu menghapusnya setelah selesai.

---

## Konsep Rust yang Dipelajari

- **Struct & Enum** untuk memodelkan domain pembayaran.
- **Enum dengan data** (`VirtualAccount { bank }`, `Qris { qr_payload }`).
- **Trait & implementasi** untuk abstraksi payment gateway.
- **Generics** (`fn create_payment<G: PaymentGateway>`).
- **`Result<T, String>` dan `?`** untuk error handling.
- **Pattern matching** (`match`, `if let`, `matches!`).
- **Borrowing & ownership** — `&mut self`, `&self`, `clone()` saat perlu menyimpan.
- **`Option`** untuk pencarian data yang mungkin tidak ada.
- **Serde** untuk persistensi JSON.
- **Unit testing** dengan `#[cfg(test)]` dan `#[test]`.

---

## Struktur File

```
payment-simulator-rust/
├── Cargo.toml          # dependency project
├── Cargo.lock
├── payments.json       # database transaksi (dibuat otomatis)
├── src/
│   └── main.rs         # seluruh logic aplikasi + unit test
└── README.md
```

---

## Cara Menjalankan

```bash
# jalankan aplikasi
cargo run

# jalankan semua test
cargo test
```

---

## Ide untuk Langkah Selanjutnya

- [ ] Pisahkan kode ke beberapa module (`model.rs`, `store.rs`, `gateway.rs`, `ui.rs`).
- [ ] Tambahkan `expires_at` dan proses auto-expire berdasarkan waktu.
- [ ] Gunakan custom error type (`enum PaymentError`) alih-alih `String`.
- [ ] Tambahkan riwayat perubahan status (audit log).
- [ ] Simpan customer sebagai daftar terpisah, bukan hanya nama di transaksi.
- [ ] Tambahkan test untuk kasus nama kosong dan input nominal tidak valid.
