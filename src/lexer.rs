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

    // This is the line where i check for eaxh word is a token
    while pos < bytes.len() {
        let b = bytes[pos];

        if b == b' ' {
            pos += 1;
            continue;
        }

        // Is b an ascii digit (This b was convverted to the ascii value of the char)
        if b.is_ascii_digit() {
            let start = pos;
            while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                pos += 1;
            }
            tokens.push((Token::NUMBER, number[start..pos].to_string()));
            continue;
        }
        // Is b an ascii alphabetic
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = pos;
            while pos < bytes.len() && {bytes[pos].is_ascii_alphanumeric() || bytes[pos] == b'_'}  {
                pos += 1;
                
            }
            tokens.push((Token::IDENTIFIER, number[start..pos].to_string()));
            continue;
        }


        // This is where i check for the single and multiple characters
        match b {
            b'=' => {
                if pos + 1 < bytes.len() && bytes[pos+1] == b'=' {
                    tokens.push((Token::EQ, "==".to_string()));
                    pos += 2;
                    continue;
                }
                else {
                    tokens.push((Token::ASSIGN, "=".to_string()));
                    pos += 1;
                    continue;
                }
            },

            b'!' => {
                if pos + 1 < bytes.len() && bytes[pos+1] == b'=' {
                    tokens.push((Token::NEQ, "!=".to_string()));
                    pos += 2;
                    continue;
                }
                else {
                    tokens.push((Token::NOT, "!".to_string()));
                    pos += 1;
                    continue;
                }
            },

            b'<' => {
                if pos + 1 < bytes.len() && bytes[pos+1] == b'=' {
                    tokens.push((Token::LTE, "<=".to_string()));
                    pos += 2;
                    continue;
                    }
                else {
                    tokens.push((Token::LT, "<".to_string()));
                    pos += 1;
                    continue;
                }
            },
            b'>' => {
                if pos + 1 < bytes.len() && bytes[pos+1] == b'=' {
                    tokens.push((Token::GTE, ">=".to_string()));
                    pos += 2;
                    continue;
                }
                else {
                    tokens.push((Token::GT, ">".to_string()));
                    pos += 1;
                    continue;
                }
            },
            b'&' => {
                if pos + 1 < bytes.len() && bytes[pos+1] == b'&' {
                    tokens.push((Token::AND, "&&".to_string()));
                    pos += 2;
                    continue;
                }
                else {
                    tokens.push((Token::BITWISEAND, "&".to_string()));
                    pos += 1;
                    continue;
                }
            },
            b'|' => {
                if pos + 1 < bytes.len() && bytes[pos+1] == b'|'{
                    tokens.push((Token::OR, "||".to_string()));
                    pos += 2;
                    continue;
                }
                else {
                    tokens.push((Token::BITWISEOR, "|".to_string()));
                    pos += 1;
                    continue;
                }
            },
            b'+' => { tokens.push((Token::PLUS, '+'.to_string())); pos += 1; },
            b'-' => { tokens.push((Token::MINUS, '-'.to_string())); pos += 1; },
            b'*' => { tokens.push((Token::STAR, '*'.to_string())); pos += 1; },
            b'/' => { tokens.push((Token::SLASH, '/'.to_string())); pos += 1; },
            b'(' => { tokens.push((Token::LPAREN, '('.to_string())); pos += 1; },
            b')' => { tokens.push((Token::RPAREN, ')'.to_string())); pos += 1; },
            b'{' => { tokens.push((Token::LBRACE, '{'.to_string())); pos += 1; },
            b'}' => { tokens.push((Token::RBRACE, '}'.to_string())); pos += 1; },
            b';' => { tokens.push((Token::SEMICOLON, ';'.to_string())); pos += 1; },
            b',' => { tokens.push((Token::COMMA, ','.to_string())); pos += 1; },
            _ => {
                return Err(format!("Unexpected char {} at position {}", b as char, pos));
            },
        
        }

    }

    Ok(tokens)

}