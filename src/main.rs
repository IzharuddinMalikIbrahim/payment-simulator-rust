use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use uuid::Uuid;

// ==========================================
// CONFIGURATION
// ==========================================

const DATABASE_FILE: &str = "payments.json";
const MIN_PAYMENT_AMOUNT: u64 = 1_000;

// ==========================================
// 1. PAYMENT STATUS
// ==========================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum PaymentStatus {
    Pending,
    Paid,
    Failed,
    Expired,
}

// ==========================================
// 2. CUSTOMER MODEL
// ==========================================

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Customer {
    name: String,
}

// ==========================================
// 3. PAYMENT METHOD
// ==========================================

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
enum Bank {
    Bca,
    Bni,
    Bri,
    Mandiri,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
enum PaymentMethod {
    Qris,
    VirtualAccount { bank: Bank },
}

// ==========================================
// 4. PAYMENT INSTRUCTION
// ==========================================

#[derive(Debug, Clone, Serialize, Deserialize)]
enum PaymentInstruction {
    Qris { qr_payload: String },

    VirtualAccount { bank: Bank, account_number: String },
}

// ==========================================
// 5. PAYMENT MODEL
// ==========================================

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Payment {
    id: Uuid,
    customer: Customer,
    amount: u64,
    method: PaymentMethod,
    status: PaymentStatus,
    instruction: PaymentInstruction,
}

// ==========================================
// 6. PAYMENT GATEWAY TRAIT
// ==========================================

trait PaymentGateway {
    fn create_instruction(
        &self,
        payment_id: Uuid,
        method: &PaymentMethod,
    ) -> Result<PaymentInstruction, String>;
}

// ==========================================
// 7. MOCK PAYMENT GATEWAY
// ==========================================

struct MockPaymentGateway;

impl PaymentGateway for MockPaymentGateway {
    fn create_instruction(
        &self,
        payment_id: Uuid,
        method: &PaymentMethod,
    ) -> Result<PaymentInstruction, String> {
        match method {
            PaymentMethod::Qris => {
                let payload = format!("RUSTPAY://QRIS/{}", payment_id);

                Ok(PaymentInstruction::Qris {
                    qr_payload: payload,
                })
            }

            PaymentMethod::VirtualAccount { bank } => {
                let compact_id = payment_id.simple().to_string();

                let account_number = format!("8800{}", &compact_id[..10]);

                Ok(PaymentInstruction::VirtualAccount {
                    bank: *bank,
                    account_number,
                })
            }
        }
    }
}

// ==========================================
// 8. PAYMENT STORE
// ==========================================

struct PaymentStore {
    payments: Vec<Payment>,
    file_path: PathBuf,
}

impl PaymentStore {
    // --------------------------------------
    // LOAD DATA FROM JSON
    // --------------------------------------

    fn load(file_path: impl Into<PathBuf>) -> Result<Self, String> {
        let file_path = file_path.into();

        let payments = match fs::read_to_string(&file_path) {
            Ok(content) => serde_json::from_str::<Vec<Payment>>(&content)
                .map_err(|error| format!("Gagal membaca JSON: {}", error))?,

            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),

            Err(error) => {
                return Err(format!("Gagal membaca file: {}", error));
            }
        };

        Ok(Self {
            payments,
            file_path,
        })
    }

    // --------------------------------------
    // SAVE DATA TO JSON
    // --------------------------------------

    fn save(&self) -> Result<(), String> {
        let json = serde_json::to_string_pretty(&self.payments)
            .map_err(|error| format!("Gagal mengubah data JSON: {}", error))?;

        fs::write(&self.file_path, json)
            .map_err(|error| format!("Gagal menyimpan data: {}", error))?;

        Ok(())
    }

    // --------------------------------------
    // CREATE PAYMENT
    // --------------------------------------

    fn create_payment<G: PaymentGateway>(
        &mut self,
        gateway: &G,
        customer: Customer,
        amount: u64,
        method: PaymentMethod,
    ) -> Result<Payment, String> {
        if customer.name.trim().is_empty() {
            return Err("Nama customer wajib diisi".to_string());
        }

        if amount < MIN_PAYMENT_AMOUNT {
            return Err("Minimum pembayaran Rp1.000".to_string());
        }

        let id = Uuid::new_v4();

        let instruction = gateway.create_instruction(id, &method)?;

        let payment = Payment {
            id,
            customer,
            amount,
            method,
            status: PaymentStatus::Pending,
            instruction,
        };

        self.payments.push(payment.clone());

        // Jika penyimpanan gagal, batalkan penambahan di memory.
        if let Err(error) = self.save() {
            self.payments.pop();
            return Err(error);
        }

        Ok(payment)
    }

    // --------------------------------------
    // UPDATE PAYMENT STATUS
    // --------------------------------------

    fn update_status(&mut self, id: Uuid, new_status: PaymentStatus) -> Result<(), String> {
        let index = self
            .payments
            .iter()
            .position(|payment| payment.id == id)
            .ok_or_else(|| "Transaksi tidak ditemukan".to_string())?;

        let current_status = self.payments[index].status;

        if current_status != PaymentStatus::Pending {
            return Err(format!(
                "Transaksi tidak dapat diubah dari {:?}",
                current_status
            ));
        }

        if new_status == PaymentStatus::Pending {
            return Err("Status tujuan tidak valid".to_string());
        }

        self.payments[index].status = new_status;

        // Kembalikan status jika penyimpanan gagal.
        if let Err(error) = self.save() {
            self.payments[index].status = current_status;
            return Err(error);
        }

        Ok(())
    }

    // --------------------------------------
    // GET PAYMENT DETAIL
    // --------------------------------------

    fn get_payment(&self, id: Uuid) -> Option<&Payment> {
        self.payments.iter().find(|payment| payment.id == id)
    }

    // --------------------------------------
    // GET ALL PAYMENTS
    // --------------------------------------

    fn get_all_payments(&self) -> &[Payment] {
        &self.payments
    }
}

// ==========================================
// 9. TERMINAL INPUT
// ==========================================

fn input(prompt: &str) -> String {
    print!("{}", prompt);

    io::stdout().flush().expect("Gagal menampilkan prompt");

    let mut value = String::new();

    io::stdin()
        .read_line(&mut value)
        .expect("Gagal membaca input");

    value.trim().to_string()
}

fn input_uuid(prompt: &str) -> Option<Uuid> {
    let value = input(prompt);

    match Uuid::parse_str(&value) {
        Ok(id) => Some(id),

        Err(_) => {
            println!("Transaction ID tidak valid");
            None
        }
    }
}

// ==========================================
// 10. CHOOSE PAYMENT METHOD
// ==========================================

fn choose_payment_method() -> Option<PaymentMethod> {
    println!("\nPilih metode pembayaran:");
    println!("1. QRIS");
    println!("2. Virtual Account");

    match input("Pilihan: ").as_str() {
        "1" => Some(PaymentMethod::Qris),

        "2" => {
            println!("\nPilih bank:");
            println!("1. BCA");
            println!("2. BNI");
            println!("3. BRI");
            println!("4. Mandiri");

            let bank = match input("Pilihan bank: ").as_str() {
                "1" => Bank::Bca,
                "2" => Bank::Bni,
                "3" => Bank::Bri,
                "4" => Bank::Mandiri,

                _ => {
                    println!("Bank tidak tersedia");
                    return None;
                }
            };

            Some(PaymentMethod::VirtualAccount { bank })
        }

        _ => {
            println!("Metode pembayaran tidak tersedia");
            None
        }
    }
}

// ==========================================
// 11. DISPLAY PAYMENT
// ==========================================

fn print_payment(payment: &Payment) {
    println!("\n------------------------------");
    println!("TRANSACTION DETAIL");
    println!("------------------------------");

    println!("ID       : {}", payment.id);
    println!("Customer : {}", payment.customer.name);
    println!("Amount   : Rp{}", payment.amount);
    println!("Method   : {:?}", payment.method);
    println!("Status   : {:?}", payment.status);

    match &payment.instruction {
        PaymentInstruction::Qris { qr_payload } => {
            println!("QR Payload: {}", qr_payload);
        }

        PaymentInstruction::VirtualAccount {
            bank,
            account_number,
        } => {
            println!("Bank     : {:?}", bank);
            println!("VA Number: {}", account_number);
        }
    }

    println!("------------------------------");
}

// ==========================================
// 12. UPDATE PAYMENT STATUS MENU
// ==========================================

fn update_payment_status(store: &mut PaymentStore, status: PaymentStatus) {
    let id = match input_uuid("Transaction ID: ") {
        Some(id) => id,

        None => return,
    };

    match store.update_status(id, status) {
        Ok(()) => {
            println!("Payment berhasil diubah menjadi {:?}", status);
        }

        Err(error) => {
            println!("Error: {}", error);
        }
    }
}

// ==========================================
// 13. MAIN APPLICATION
// ==========================================

fn main() {
    let mut store = match PaymentStore::load(DATABASE_FILE) {
        Ok(store) => store,

        Err(error) => {
            eprintln!("Database error: {}", error);
            return;
        }
    };

    let gateway = MockPaymentGateway;

    println!("RustPay Payment Simulator v3");
    println!("Total transaksi: {}", store.get_all_payments().len());

    loop {
        println!("\n================================");
        println!("       RUST PAYMENT SIMULATOR");
        println!("================================");

        println!("1. Create Payment");
        println!("2. Simulate Payment Success");
        println!("3. Simulate Payment Failed");
        println!("4. Simulate Payment Expired");
        println!("5. Check Payment");
        println!("6. List All Payments");
        println!("7. Exit");

        let choice = input("\nPilih menu: ");

        match choice.as_str() {
            // CREATE PAYMENT
            "1" => {
                println!("\n--- CREATE PAYMENT ---");

                let customer = Customer {
                    name: input("Nama customer: "),
                };

                let amount_input = input("Nominal pembayaran: ");

                let amount: u64 = match amount_input.parse() {
                    Ok(value) => value,

                    Err(_) => {
                        println!("Nominal tidak valid");
                        continue;
                    }
                };

                let method = match choose_payment_method() {
                    Some(method) => method,

                    None => continue,
                };

                match store.create_payment(&gateway, customer, amount, method) {
                    Ok(payment) => {
                        println!("\nPayment berhasil dibuat!");
                        print_payment(&payment);
                    }

                    Err(error) => {
                        println!("Error: {}", error);
                    }
                }
            }

            // PAYMENT SUCCESS
            "2" => {
                update_payment_status(&mut store, PaymentStatus::Paid);
            }

            // PAYMENT FAILED
            "3" => {
                update_payment_status(&mut store, PaymentStatus::Failed);
            }

            // PAYMENT EXPIRED
            "4" => {
                update_payment_status(&mut store, PaymentStatus::Expired);
            }

            // CHECK PAYMENT
            "5" => {
                let id = match input_uuid("Transaction ID: ") {
                    Some(id) => id,

                    None => continue,
                };

                match store.get_payment(id) {
                    Some(payment) => {
                        print_payment(payment);
                    }

                    None => {
                        println!("Transaksi tidak ditemukan");
                    }
                }
            }

            // LIST PAYMENTS
            "6" => {
                let payments = store.get_all_payments();

                if payments.is_empty() {
                    println!("Belum ada transaksi");
                } else {
                    println!("\n--- ALL TRANSACTIONS ---");

                    for payment in payments {
                        println!(
                            "{} | {} | Rp{} | {:?}",
                            payment.id, payment.customer.name, payment.amount, payment.status
                        );
                    }
                }
            }

            // EXIT
            "7" => {
                println!("Terima kasih!");
                break;
            }

            _ => {
                println!("Menu tidak tersedia");
            }
        }
    }
}

// ==========================================
// 14. UNIT TESTS
// ==========================================

#[cfg(test)]
mod tests {

    use super::*;

    fn test_path() -> PathBuf {
        std::env::temp_dir().join(format!("rust_payment_{}.json", Uuid::new_v4()))
    }

    fn create_sample_payment(store: &mut PaymentStore) -> Payment {
        store
            .create_payment(
                &MockPaymentGateway,
                Customer {
                    name: "Malik".to_string(),
                },
                150_000,
                PaymentMethod::Qris,
            )
            .expect("Payment harus berhasil dibuat")
    }

    #[test]
    fn reject_payment_below_minimum() {
        let path = test_path();

        let mut store = PaymentStore::load(path.clone()).unwrap();

        let result = store.create_payment(
            &MockPaymentGateway,
            Customer {
                name: "Malik".to_string(),
            },
            500,
            PaymentMethod::Qris,
        );

        assert!(result.is_err());

        drop(store);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn create_payment_with_uuid() {
        let path = test_path();

        let mut store = PaymentStore::load(path.clone()).unwrap();

        let payment = create_sample_payment(&mut store);

        assert_ne!(payment.id, Uuid::nil());

        drop(store);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn payment_can_only_be_updated_once() {
        let path = test_path();

        let mut store = PaymentStore::load(path.clone()).unwrap();

        let payment = create_sample_payment(&mut store);

        store
            .update_status(payment.id, PaymentStatus::Paid)
            .unwrap();

        let result = store.update_status(payment.id, PaymentStatus::Failed);

        assert!(result.is_err());

        assert_eq!(
            store.get_payment(payment.id).unwrap().status,
            PaymentStatus::Paid
        );

        drop(store);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn payment_is_persisted_to_json() {
        let path = test_path();

        let mut store = PaymentStore::load(path.clone()).unwrap();

        let payment = create_sample_payment(&mut store);

        drop(store);

        let loaded_store = PaymentStore::load(path.clone()).unwrap();

        assert_eq!(loaded_store.get_all_payments().len(), 1);

        assert!(loaded_store.get_payment(payment.id).is_some());

        drop(loaded_store);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn virtual_account_instruction_is_created() {
        let path = test_path();

        let mut store = PaymentStore::load(path.clone()).unwrap();

        let payment = store
            .create_payment(
                &MockPaymentGateway,
                Customer {
                    name: "Malik".to_string(),
                },
                200_000,
                PaymentMethod::VirtualAccount { bank: Bank::Bca },
            )
            .unwrap();

        assert!(matches!(
            payment.instruction,
            PaymentInstruction::VirtualAccount { .. }
        ));

        drop(store);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn expired_payment_cannot_be_paid_again() {
        let path = test_path();

        let mut store = PaymentStore::load(path.clone()).unwrap();

        let payment = create_sample_payment(&mut store);

        store
            .update_status(payment.id, PaymentStatus::Expired)
            .unwrap();

        let result = store.update_status(payment.id, PaymentStatus::Paid);

        assert!(result.is_err());

        drop(store);
        let _ = fs::remove_file(path);
    }
}
