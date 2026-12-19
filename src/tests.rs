use super::*;

#[test]
fn test_set_users() {
    let expected = vec![1_i64, 2, 3];
    unsafe {
        env::set_var("BOBERT_USERS", "1,2,3");
    }
    assert_eq!(set_users().clone(), expected);
}
#[test]
fn test_set_nicknames() {
    let expected = vec!["first", "second", "third"];
    unsafe {
        env::set_var("BOBERT_NICKNAMES", "first,second,third");
    }
    assert_eq!(set_nicknames().clone(), expected);
}