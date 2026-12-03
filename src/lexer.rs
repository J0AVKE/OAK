#[derive(Debug, PartialEq)]
pub enum Token {
    // This is the single characters
    NUMBER, IDENTIFIER, PLUS,
    MINUS, STAR, SLASH,
    ASSIGN, LPAREN, RPAREN,
    LBRACE, RBRACE, SEMICOLON,
    COMMA, LT, GT,
    BITWISEAND, BITWISEOR, NOT,

    //multi characters
    EQ, NEQ, LTE,
    GTE, AND, OR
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
        if bytes[pos] as char == '=' {
            if pos + 1 < bytes.len() && bytes[pos+1] as char == '=' {
                tokens.push((Token::EQ, "==".to_string()));
                pos += 2;
                continue;
            }
            else {
                tokens.push((Token::ASSIGN, b.to_string()));
                pos += 1;
                continue;
            }
        }
        else if bytes[pos] as char == '!' {
            if pos + 1 < bytes.len() && bytes[pos+1] as char == '=' {
                tokens.push((Token::NEQ, "!=".to_string()));
                pos += 2;
                continue;
            }
            else {
                tokens.push((Token::NOT, "!".to_string()));
                pos += 1;
                continue;
            }
        }
        else if bytes[pos] as char == '<' {
            if pos + 1 < bytes.len() && bytes[pos+1] as char == '=' {
                tokens.push((Token::LTE, "<=".to_string()));
                pos += 2;
                continue;
            }
            else {
                tokens.push((Token::LT, "<".to_string()));
                pos += 1;
                continue;
            }
        }
        else if bytes[pos] as char == '>' {
            if pos + 1 < bytes.len() && bytes[pos+1] as char == '=' {
                tokens.push((Token::GTE, ">=".to_string()));
                pos += 2;
                continue;
            }
            else {
                tokens.push((Token::GT, ">".to_string()));
                pos += 1;
                continue;
            }
        }
        else if bytes[pos] as char == '&' {
            if pos + 1 < bytes.len() && bytes[pos+1] as char == '&' {
                tokens.push((Token::AND, "&&".to_string()));
                pos += 2;
                continue;
            }
            else {
                tokens.push((Token::BITWISEAND, "&".to_string()));
                pos += 1;
                continue;
            }
        }
        else if bytes[pos] as char == '|' {
            if pos + 1 < bytes.len() && bytes[pos+1] as char == '|' {
                tokens.push((Token::OR, "||".to_string()));
                pos += 2;
                continue;
            }
            else {
                tokens.push((Token::BITWISEOR, "|".to_string()));
                pos += 1;
                continue;
            }
        }
        else {
            match b {
                b'+' => tokens.push((Token::PLUS, b.to_string())),
                b'-' => tokens.push((Token::MINUS, b.to_string())),
                b'*' => tokens.push((Token::STAR, b.to_string())),
                b'/' => tokens.push((Token::SLASH, b.to_string())),
                b'(' => tokens.push((Token::LPAREN, b.to_string())),
                b')' => tokens.push((Token::RPAREN, b.to_string())),
                b'{' => tokens.push((Token::LBRACE, b.to_string())),
                b'}' => tokens.push((Token::RBRACE, b.to_string())),
                b';' => tokens.push((Token::SEMICOLON, b.to_string())),
                b',' => tokens.push((Token::COMMA, b.to_string())),
                _ => {},
            }
            pos += 1;
        }
        

        return Err(format!("Unexpected char {} at position {}", b as char, pos));
    }

    println!("{:?}", tokens);
    Ok(tokens)

}