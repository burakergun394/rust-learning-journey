pub fn run(){

    println!("--- Learning Start ---");

    let status = OrderStatus::Completed;
    println!("Order status: {}", status.description());
    println!("{status:?}");
    
    let cash = PaymentMethod::Cash;
    let card = PaymentMethod::CreditCard(String::from("1234"));
    let transfer = PaymentMethod::BankTransfer {
        iban: String::from("TR123456"),
        amount: 1000,
    };
    process_payment(cash);
    process_payment(card);
    process_payment(transfer);

    println!("--- Learning End ---");
}

#[derive(Debug)]
enum OrderStatus {
    Pending,
    Processing,
    Completed,
    Cancelled,
}

impl OrderStatus {

     fn description(&self) -> &str {
        match self {
            Self::Pending => "Pending",
            Self::Processing => "Processing",
            Self::Completed => "Completed",
            Self::Cancelled => "Cancelled",
        }
    }
}

enum PaymentMethod {
    Cash,
    CreditCard(String),
    BankTransfer {
        iban: String,
        amount: u64
    }
}

fn process_payment(payment: PaymentMethod) {
    match payment {
        PaymentMethod::Cash => {
            println!("Cash payment");
        }
        PaymentMethod::CreditCard(number) => {
            println!("Card: {number}");
        }
        PaymentMethod::BankTransfer { iban, amount } => {
            println!("Transfer: {iban}, {amount}");
        }
    }
}