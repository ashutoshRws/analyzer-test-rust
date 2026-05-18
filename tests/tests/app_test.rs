use analyzer_test_rust::models::user::create_user;
use analyzer_test_rust::utils::greeter::greet;

#[test]
fn greet_works() {
    assert_eq!(greet("world"), "Hello, world");
}

#[test]
fn create_user_works() {
    assert_eq!(create_user("a").name, "a");
}
