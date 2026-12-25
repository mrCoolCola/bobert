use super::*;

#[test]
// test for correct parsing of the BOBERT_USERS env variable
fn test_set_users() {
    let expected = vec![1_i64, 2, 3];
    unsafe { env::set_var("BOBERT_USERS", "1,2,3") };
    assert_eq!(users::set_users().clone(), expected);
}
#[test]
// test for correct parsing of the BOBERT_NICKNAMES env variable
fn test_set_nicknames() {
    let expected = vec!["first", "second", "third"];
    unsafe { env::set_var("BOBERT_NICKNAMES", "first,second,third") };
    assert_eq!(users::set_nicknames().clone(), expected);
}
#[test]
// test for correct order of nicknames for users
fn test_get_nickname() {
    unsafe {
        env::set_var("BOBERT_USERS", "1,2,3");
        env::set_var("BOBERT_NICKNAMES", "first,second,third");
    };
    let users = users::set_users();
    let nickname_for_id1 = users::get_nickname(users.to_vec(), 1);
    assert_eq!(nickname_for_id1, "first");
}