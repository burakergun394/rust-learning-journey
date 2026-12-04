pub fn run() {
    println!("--- Exercise Start ---");

    let mut account = BankAccount::new(1, String::from("Admin"));

    account.deposit(1000);
    println!("Deposit: 1000");

    println!("Withdrawal: {}", account.withdraw(300));
    println!("Withdrawal: {}", account.withdraw(900));

    account.print_info();

    println!("--- Exercise End ---");
}

struct BankAccount {
    id: u32,
    owner: String,
    balance: u64,
}

impl BankAccount {
    fn new(id: u32, owner: String) -> Self {
        Self {
            id,
            owner,
            balance: 0,
        }
    }

    fn deposit(&mut self, amount: u64) {
        self.balance += amount;
    }

    fn withdraw(&mut self, amount: u64) -> bool {
        if amount > self.balance {
            return false;
        }

        self.balance -= amount;
        true
    }

    fn print_info(&self) {
        println!("Account ID: {}", self.id);
        println!("Owner: {}", self.owner);
        println!("Balance: {}", self.balance);
    }
}