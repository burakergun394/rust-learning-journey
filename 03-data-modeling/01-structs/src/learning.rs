pub fn run(){

    println!("--- Learning Start ---");

    let user1 = User {
        id: 1,
        username: String::from("alice"),
        is_active: true,
    };

    let mut user2 = User {
        id: 2,
        username: String::from("bob"),
        is_active: false,
    };

    user2.is_active = true;

    let user3 = create_user(3, String::from("charlie"));
    let user4 = User {
        id: 4,
        ..user1
    };

    let mut user5 = User::new(5, String::from("dave"));
    user5.print_info();
    user5.deactivate();
    user5.print_info();

    let user_id = UserId(1);
    let order_id = OrderId(2);

    println!("User ID: {}, Order ID: {}", user_id.0, order_id.0);

    println!("--- Learning End ---");
}


fn create_user(id: u32, username: String) -> User {
    User {
        id,
        username,
        is_active: true,
    }
}

struct User {
    id: u32,
    username: String,
    is_active: bool,
}

impl User {

    fn new(id: u32, username: String) -> Self  {
        Self {
            id,
            username,
            is_active: true,
        }
    }

    fn deactivate(&mut self) {
        self.is_active = false;
    }

     fn print_info(&self) {
        println!("{} - {}", self.username, self.is_active);
    }
}

struct UserId(u32);
struct OrderId(u32);

