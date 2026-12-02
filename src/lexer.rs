#[derive(Debug, PartialEq)]
pub enum Token {
    NUMBER,
    IDENTIFIER
}

pub fn lexer(number: &str) -> Result<Vec<(Token, String)>, String> {
    let mut pos = 0;
    let bytes = number.as_bytes();

    let mut tokens:Vec<(Token, String)> = Vec::new();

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
            tokens.push((Token::NUMBER, number[start..pos].to_string()));
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = pos;
            while pos < bytes.len() && {bytes[pos].is_ascii_alphanumeric() || bytes[pos] == b'_'}  {
                pos += 1;
            }
            tokens.push((Token::IDENTIFIER, number[start..pos].to_string()));
            continue;
        }

        return Err(format!("Unexpected char {} at position {}", b as char, pos));
    }

    Ok(tokens)

}