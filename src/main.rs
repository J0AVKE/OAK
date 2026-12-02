fn lexer(number: &str) -> Result<Vec<String>, String> {
    let mut pos = 0;
    let bytes = number.as_bytes();

    let mut tokens= Vec::new();

    while pos < bytes.len() {
        let b = bytes[pos];

        if b == b' ' {
            pos += 1;
            continue;
        }

        if b.is_ascii_digit() {
            let start = pos;
            while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                pos += 1;
            }
            tokens.push(number[start..pos].to_string());
            continue;
        }

        return Err(format!("Unexpected char {} at position {}", b as char, pos));
    }

    Ok(tokens)

}

fn main() {
    assert_eq!(lexer("4 2").unwrap(), vec!["4", "2"]);
    assert_eq!(lexer("42").unwrap(), vec!["42"]);
    assert_eq!(lexer("4271").unwrap(), vec!["4271"]);
    assert_eq!(lexer("   ").unwrap(), Vec::<String>::new());
    assert!(lexer("4 a").is_err());
    println!("all pass");lexer("4 2");
}
