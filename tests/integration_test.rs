use pretty_assertions::assert_eq;
use sigmaos_yes::{emit, line};
use std::io::Cursor;

#[test]
fn default_line_is_y() {
    assert_eq!(line(&[]), "y");
}

#[test]
fn args_join_with_space() {
    assert_eq!(line(&["hello".into(), "world".into()]), "hello world");
}

#[test]
fn emit_writes_count_lines() {
    let mut c = Cursor::new(Vec::new());
    let n = emit("abc", &mut c, 3).unwrap();
    assert_eq!(n, 3);
    assert_eq!(
        String::from_utf8(c.into_inner()).unwrap(),
        "abc\nabc\nabc\n"
    );
}

#[test]
fn emit_empty_text() {
    let mut c = Cursor::new(Vec::new());
    emit("", &mut c, 2).unwrap();
    assert_eq!(String::from_utf8(c.into_inner()).unwrap(), "\n\n");
}
