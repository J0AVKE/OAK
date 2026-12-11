#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    // This is the single characters
    NUMBER, IDENTIFIER, PLUS,
    MINUS, STAR, SLASH,
    ASSIGN, LPAREN, RPAREN,
    LBRACE, RBRACE, SEMICOLON,
    COMMA, LT, GT,
    BITWISEAND, BITWISEOR, NOT,
    FALSE, TRUE,

    //multi characters
    EQ, NEQ, LTE,
    GTE, AND, OR,

    // Keywords
    VAR, IF, WHILE,
    FOR,

    // EOF
    EOF
}

pub fn lexer(number: &str) -> Result<Vec<(&str, Token)>, String> {
    let mut tokens:Vec<(&str, Token)> = Vec::new();
    
    let mut pos = 0;
    let bytes = number.as_bytes();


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
            let num: &str = &number[start..pos];
            tokens.push((num, Token::NUMBER));
            continue;
        }
        // Is b an ascii alphabetic
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = pos;
            while pos < bytes.len() && {bytes[pos].is_ascii_alphanumeric() || bytes[pos] == b'_'}  {
                pos += 1;
            }
            
            // from the start of the letter after a space to the end of the word.
            let word = &number[start..pos];

            // Am checking for a specific keyword.
            match word {
                "var" => tokens.push(("var", Token::VAR)),
                "false" => tokens.push(("false", Token::FALSE)),
                "true" => tokens.push(("true", Token::TRUE)),
                "if" => tokens.push(("if", Token::IF)),
                "while" => tokens.push(("while",Token::WHILE)),
                "for" => tokens.push(("for",Token::FOR)),
                _ => tokens.push((word, Token::IDENTIFIER)),
            }
            continue;
        }


        // This is where i check for the single and multiple characters
        match b {
            b'=' => {
                if pos + 1 < bytes.len() && bytes[pos+1] == b'=' {
                    tokens.push(("==", Token::EQ));
                    pos += 2;
                    continue;
                }
                else {
                    tokens.push(("=", Token::ASSIGN));
                    pos += 1;
                    continue;
                }
            },

            b'!' => {
                if pos + 1 < bytes.len() && bytes[pos+1] == b'=' {
                    tokens.push(("!=", Token::NEQ));
                    pos += 2;
                    continue;
                }
                else {
                    tokens.push(("!", Token::NOT));
                    pos += 1;
                    continue;
                }
            },

            b'<' => {
                if pos + 1 < bytes.len() && bytes[pos+1] == b'=' {
                    tokens.push(("<=", Token::LTE));
                    pos += 2;
                    continue;
                    }
                else {
                    tokens.push(("<", Token::LT));
                    pos += 1;
                    continue;
                }
            },
            b'>' => {
                if pos + 1 < bytes.len() && bytes[pos+1] == b'=' {
                    tokens.push((">=", Token::GTE));
                    pos += 2;
                    continue;
                }
                else {
                    tokens.push((">", Token::GT));
                    pos += 1;
                    continue;
                }
            },
            b'&' => {
                if pos + 1 < bytes.len() && bytes[pos+1] == b'&' {
                    tokens.push(("&&", Token::AND));
                    pos += 2;
                    continue;
                }
                else {
                    tokens.push(("&", Token::BITWISEAND));
                    pos += 1;
                    continue;
                }
            },
            b'|' => {
                if pos + 1 < bytes.len() && bytes[pos+1] == b'|'{
                    tokens.push(("||", Token::OR));
                    pos += 2;
                    continue;
                }
                else {
                    tokens.push(("|", Token::BITWISEOR));
                    pos += 1;
                    continue;
                }
            },
            b'+' => { tokens.push(("+", Token::PLUS)); pos += 1; },
            b'-' => { tokens.push(("-", Token::MINUS)); pos += 1; },
            b'*' => { tokens.push(("*", Token::STAR)); pos += 1; },
            b'/' => { tokens.push(("/", Token::SLASH)); pos += 1; },
            b'(' => { tokens.push(("(", Token::LPAREN)); pos += 1; },
            b')' => { tokens.push((")", Token::RPAREN)); pos += 1; },
            b'{' => { tokens.push(("{", Token::LBRACE)); pos += 1; },
            b'}' => { tokens.push(("}", Token::RBRACE)); pos += 1; },
            b';' => { tokens.push((";", Token::SEMICOLON)); pos += 1; },
            b',' => { tokens.push((",", Token::COMMA)); pos += 1; },
            _ => {
                return Err(format!("Unexpected char {} at position {}", b as char, pos));
            },
        
        }

    }

    // Then i append/push all the wordings i found into the tokens vector
    tokens.push(("EOF", Token::EOF));

    Ok(tokens)

}