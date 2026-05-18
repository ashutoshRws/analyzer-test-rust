use analyzer_test_rust::models::user::create_user;
use analyzer_test_rust::utils::greeter::greet;

fn main() {
    let user = create_user("tester");
    println!("{}", greet(&user.name));
}
