use std::collections::HashMap;
use std::io::{self, Write};

// status transaksi
#[derive(Debug, Clone, Copy, PartialEq)]
enum PaymentStatus {
    Pending,
    Paid,
    Failed,
}

// Data Transaksi
#[derive(Debug, Clone)]
struct Payment {
    id: u64,
    customer: String,
    amount: u64,
    status: PaymentStatus,
}

// Payment Simulator
struct PaymentSimulator {
    payments: HashMap<u64, Payment>,
    next_id: u64,
}

impl PaymentSimulator {
    // Membuat instance baru
    fn new() -> Self {
        Self {
            payments: HashMap::new(),
            next_id: 1,
        }
    }

    // Membuat transaksi
    fn create_payment(
        &mut self,
        customer: String,
        amount: u64,
    ) -> Result<u64, String> {
        if customer.trim().is_empty() {
            return Err("Nama customer wajib diisi".to_string());
        }

        if amount < 1_000 {
            return Err("Minimum pembayaran adalah Rp1.000".to_string());
        }

        let id = self.next_id;

        let payment = Payment {
            id,
            customer,
            amount,
            status: PaymentStatus::Pending,
        };

        self.payments.insert(id, payment);
        self.next_id += 1;

        Ok(id)
    }

    // Simulasi Pembayaran Berhasil
    fn simulate_payment(
        &mut self,
        id: u64,
    ) -> Result<(), String> {
        let payment = self.payments.get_mut(&id).ok_or_else(|| "Transaksi tidak ditemukan".to_string())?;

        match payment.status {
            PaymentStatus::Pending => {
                payment.status = PaymentStatus::Paid;
                Ok(())
            }

            PaymentStatus::Paid => {
                Err("Transaksi sudah dibayar".to_string())
            }

            PaymentStatus::Failed => {
                Err("Transaksi gagal".to_string())
            }
        }
    }

    // ======================================
    // SIMULATE PAYMENT FAILED
    // TANTANGAN 1
    // ======================================
    fn simulate_failed_payment(
        &mut self,
        id: u64,
    ) -> Result<(), String> {
        
        let payment = self.payments.get_mut(&id).ok_or_else(|| "Transaksi tidak ditemukan".to_string())?;

        match payment.status {

            PaymentStatus::Pending => {
                payment.status = PaymentStatus::Failed;
                Ok(())
            }

            PaymentStatus::Paid => {
                Err(
                    "Transaksi sudah dibayar".to_string()
                )
            }

            PaymentStatus::Failed => {
                Err(
                    "Transaksi sudah FAILED".to_string()
                )
            }
        }
    }

    // Mendapatkan detail transaksi
    fn get_payment(&self, id: u64) -> Option<&Payment> {
        self.payments.get(&id)
    }

    // ======================================
    // GET ALL PAYMENTS
    // TANTANGAN 2
    // ======================================
    fn get_all_payments(&self) -> Vec<&Payment> {

        let mut payments: Vec<&Payment> = self.payments.values().collect();

        // Urutkan berdasarkan transaction ID
        payments.sort_by_key(|payment| payment.id);

        payments
    }
}

// Membaca input terminal
fn input(prompt: &str) -> String {
    print!("{}", prompt);

    io::stdout().flush().expect("Gagal menampilkan prompt");

    let mut value = String::new();

    io::stdin().read_line(&mut value).expect("Gagal membaca input");

    value.trim().to_string()
}

// Main
fn main() {
    let mut simulator = PaymentSimulator::new();

    loop {
        println!("\n============================");
        println!("     RUST PAYMENT SIMULATOR");
        println!("============================");
        println!("1. Create Payment");
        println!("2. Simulate Payment");
        println!("3. Check Payment");
        println!("4. Exit");

        let choice = input("Pilih menu: ");

        match choice.as_str() {
            "1" => {
                let customer = input("Nama customer: ");

                let amount_input = input("Nominal pembayaran: ");

                let amount: u64 = match amount_input.parse() {
                    Ok(value) => value,
                    Err(_) => {
                        println!("Nominal harus berupa angka");
                        continue;
                    }
                };

                match simulator.create_payment(customer, amount) {
                    Ok(id) => {
                        println!("Payment berhasil dibuat!");
                        println!("Transaction ID: {}", id);
                        println!("Status: PENDING");
                    }
                    Err(error) => {
                        println!("Error: {}", error);
                    }
                }
            }

            "2" => {
                let id_input = input("Transaction ID: ");

                let id:u64 = match id_input.parse() {
                    Ok(value) => value,
                    Err(_) => {
                        println!("Transaction ID tidak valid");
                        continue;
                    }
                };

                match simulator.simulate_payment(id) {
                    Ok(()) => {
                        println!("Payment berhasil!");
                        println!("Status: PAID");
                    }
                    Err(error) => {
                        println!("Error: {}", error);
                    }
                }
            }

            // "3" => {
            //     let id_input = input("Transaction ID: ");

            //     let id: u64 = match id_input.parse() {
            //         Ok(value) => value,
            //         Err(_) => {
            //             println!("Transaction ID tidak valid");
            //             continue;
            //         }
            //     };

            //     match simulator.get_payment(id) {
            //         Some(payment) => {
            //             println!("\nPayment Detail");
            //             println!("ID       : {}", payment.id);
            //             println!("Customer : {}", payment.customer);
            //             println!("Amount   : Rp{}", payment.amount);
            //             println!("Status   : {:?}", payment.status);
            //         }

            //         None => {
            //             println!("Transaksi tidak ditemukan");
            //         }
            //     }
            // }

            "3" => {
                
                println!("\n--- PAYMENT FAILED ---");

                let id_input = input("Transaction ID: ");

                let id: u64 = match id_input.parse() {
                    Ok(value) => value,
                    Err(_) => {
                        println!("Transaction ID tidak valid");
                        continue;
                    }
                };

                match simulator.simulate_failed_payment(id) {
                    Ok(()) => {
                        println!("Payment gagal!");
                        println!("Status: FAILED");
                    }
                    Err(error) => {
                        println!("Error: {}", error);
                    }
                }
            }

            // "4" => {
            //     println!("Terima kasih!");
            //     break;
            // }

            "4" => {

                println!("\n--- PAYMENT DETAIL ---");

                let id_input = input("Transaction ID: ");

                let id: u64 = match id_input.parse() {
                    Ok(value) => value,
                    Err(_) => {
                        println!("Transaction ID tidak valid");
                        continue;
                    }
                };

                match simulator.get_payment(id) {
                    Some(payment) => {

                        println!("\nPayment Detail");
                        println!("--------------------------");
                        println!("ID       : {}", payment.id);
                        println!("Customer : {}", payment.customer);
                        println!("Amount   : Rp{}", payment.amount);
                        println!("Status   : {:?}", payment.status);
                        println!("--------------------------");
                    }

                    None => {
                        println!("Transaksi tidak ditemukan");
                    }
                }

                
            }

            "5" => {

                println!("\n--- ALL PAYMENTS ---");

                let all_payments = simulator.get_all_payments();

                if all_payments.is_empty() {
                    println!("Belum ada transaksi");
                } else {
                    for payment in all_payments {
                        println!("--------------------------");
                        println!("ID       : {}", payment.id);
                        println!("Customer : {}", payment.customer);
                        println!("Amount   : Rp{}", payment.amount);
                        println!("Status   : {:?}", payment.status);
                    }

                    println!("--------------------------");
                }
            }

            "6" => {

                println!("\nTerima kasih!");
                break;
            }

            _ => {
                println!("Menu tidak tersedia")
            }
        }
    }
}