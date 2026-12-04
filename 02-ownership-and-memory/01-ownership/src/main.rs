
/*
fn main() {

    let request_id: u32 = 1001;
    let copied_id = request_id;

    println!("Id: {request_id}");
    println!("Copy ID: {copied_id}");

    let payload = String::from("CreateUser");
    let moved_payload = payload;
    println!("Moved Payload: {moved_payload}");
    // compiled error
    // println!("Payload: {payload}");
    let cloned_payload = moved_payload.clone();
    println!("Moved Payload: {moved_payload}");
    println!("Cloned Payload: {cloned_payload}");
}
*/


fn main() {
    let payload = String::from("CreateUser");

    process_request(payload);

    println!("Payload: {payload}"); // E0382
}

fn process_request(data: String) {
    println!("Processing: {data}");
}