//! Módulo de Análise Léxica (Lexer)
//!
//! Responsável por converter o código fonte em tokens

use crate::CompileError;

/// Tipos de tokens na linguagem AstraLang
#[derive(Debug, Clone, PartialEq, Copy)]
pub enum TokenType {
    // Palavras reservadas
    KwLet,
    KwMut,
    KwConst,
    KwFn,
    KwEntity,
    KwContract,
    KwStruct,
    KwEnum,
    KwModule,
    KwUse,
    KwPub,
    KwPrivate,
    KwInternal,
    KwIf,
    KwElse,
    KwMatch,
    KwLoop,
    KwWhile,
    KwFor,
    KwIn,
    KwBreak,
    KwContinue,
    KwReturn,
    KwAsync,
    KwAwait,
    KwSpawn,
    KwThread,
    KwChannel,
    KwMutex,
    KwAtomic,
    KwAttempt,
    KwRecover,
    KwThrow,
    KwPanic,
    KwResult,
    KwSelf,
    KwSuper,
    KwCrate,
    KwWhere,
    KwImpl,
    KwTrait,
    KwType,
    KwAlias,
    KwAs,
    KwIs,
    KwRef,
    KwMove,
    KwStatic,
    KwVirtual,
    KwOverride,
    KwInherits,
    KwTrue,
    KwFalse,
    KwNull,
    KwExtern,
    KwUnsafe,
    KwCDecl,

    // Símbolos
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Dot,
    Semicolon,
    Colon,
    ColonColon,
    Question,
    Arrow,
    FatArrow,

    // Operadores
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Ampersand,
    Pipe,
    Caret,
    Tilde,
    Less,
    Greater,
    Equal,
    Exclamation,
    At,
    Dollar,
    Hash, // For attributes #[attr]

    // Operadores compostos
    PlusEqual,
    MinusEqual,
    StarEqual,
    SlashEqual,
    PercentEqual,
    AmpersandEqual,
    PipeEqual,
    CaretEqual,
    LessLess,
    GreaterGreater,
    LessEqual,
    GreaterEqual,
    EqualEqual,
    ExclamationEqual,
    AndAnd,
    OrOr,
    DotDot,
    DotDotEqual,

    // Literais
    Identifier,
    Integer,
    Float,
    StringLiteral,
    CharLiteral,

    // Fim de arquivo
    Eof,

    // Erro
    Invalid,
}

/// Representa um token no código fonte
#[derive(Debug, Clone)]
pub struct Token {
    pub type_: TokenType,
    pub lexeme: String,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn new(type_: TokenType, lexeme: String, line: usize, column: usize) -> Self {
        Self {
            type_,
            lexeme,
            line,
            column,
        }
    }
}

/// Mapa de palavras reservadas
fn keyword_map() -> std::collections::HashMap<&'static str, TokenType> {
    let mut map = std::collections::HashMap::new();
    map.insert("let", TokenType::KwLet);
    map.insert("mut", TokenType::KwMut);
    map.insert("const", TokenType::KwConst);
    map.insert("fn", TokenType::KwFn);
    map.insert("entity", TokenType::KwEntity);
    map.insert("contract", TokenType::KwContract);
    map.insert("struct", TokenType::KwStruct);
    map.insert("enum", TokenType::KwEnum);
    map.insert("module", TokenType::KwModule);
    map.insert("use", TokenType::KwUse);
    map.insert("pub", TokenType::KwPub);
    map.insert("private", TokenType::KwPrivate);
    map.insert("internal", TokenType::KwInternal);
    map.insert("if", TokenType::KwIf);
    map.insert("else", TokenType::KwElse);
    map.insert("match", TokenType::KwMatch);
    map.insert("loop", TokenType::KwLoop);
    map.insert("while", TokenType::KwWhile);
    map.insert("for", TokenType::KwFor);
    map.insert("in", TokenType::KwIn);
    map.insert("break", TokenType::KwBreak);
    map.insert("continue", TokenType::KwContinue);
    map.insert("return", TokenType::KwReturn);
    map.insert("async", TokenType::KwAsync);
    map.insert("await", TokenType::KwAwait);
    map.insert("spawn", TokenType::KwSpawn);
    map.insert("thread", TokenType::KwThread);
    map.insert("channel", TokenType::KwChannel);
    map.insert("mutex", TokenType::KwMutex);
    map.insert("atomic", TokenType::KwAtomic);
    map.insert("attempt", TokenType::KwAttempt);
    map.insert("recover", TokenType::KwRecover);
    map.insert("throw", TokenType::KwThrow);
    map.insert("panic", TokenType::KwPanic);
    map.insert("result", TokenType::KwResult);
    map.insert("self", TokenType::KwSelf);
    map.insert("super", TokenType::KwSuper);
    map.insert("crate", TokenType::KwCrate);
    map.insert("where", TokenType::KwWhere);
    map.insert("impl", TokenType::KwImpl);
    map.insert("trait", TokenType::KwTrait);
    map.insert("type", TokenType::KwType);
    map.insert("as", TokenType::KwAs);
    map.insert("is", TokenType::KwIs);
    map.insert("ref", TokenType::KwRef);
    map.insert("move", TokenType::KwMove);
    map.insert("static", TokenType::KwStatic);
    map.insert("virtual", TokenType::KwVirtual);
    map.insert("override", TokenType::KwOverride);
    map.insert("inherits", TokenType::KwInherits);
    map.insert("true", TokenType::KwTrue);
    map.insert("false", TokenType::KwFalse);
    map.insert("null", TokenType::KwNull);
    map.insert("extern", TokenType::KwExtern);
    map.insert("unsafe", TokenType::KwUnsafe);
    map.insert("cdecl", TokenType::KwCDecl);
    map
}

/// Realiza a análise léxica do código fonte
pub fn tokenize(source: &str) -> Result<Vec<Token>, CompileError> {
    let keywords = keyword_map();
    let mut tokens = Vec::new();
    let mut chars = source.chars().peekable();
    let mut line = 1;
    let mut column = 1;

    while let Some(&c) = chars.peek() {
        match c {
            // Ignorar espaços em branco
            ' ' | '\t' | '\r' => {
                chars.next();
                column += 1;
            }
            // Nova linha
            '\n' => {
                chars.next();
                line += 1;
                column = 1;
            }
            // Comentário de linha única
            '/' if chars.clone().nth(1) == Some('/') => {
                while let Some(&c) = chars.peek() {
                    if c == '\n' {
                        break;
                    }
                    chars.next();
                }
            }
            // Comentário de múltiplas linhas
            '/' if chars.clone().nth(1) == Some('*') => {
                chars.next();
                chars.next();
                column += 2;
                loop {
                    match chars.next() {
                        Some('\n') => {
                            line += 1;
                            column = 1;
                        }
                        Some('*') if chars.clone().nth(1) == Some('/') => {
                            chars.next();
                            chars.next();
                            column += 2;
                            break;
                        }
                        Some(_) => column += 1,
                        None => break,
                    }
                }
            }
            // Lifetimes: 'a, 'static, etc.
            '\'' => {
                chars.next();
                column += 1;
                let start = column;
                let mut lexeme = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_alphanumeric() || c == '_' {
                        lexeme.push(c);
                        chars.next();
                        column += 1;
                    } else {
                        break;
                    }
                }
                if lexeme.is_empty() {
                    return Err(CompileError {
                        message: "Lifetime expected after '".to_string(),
                        line,
                        column,
                        filename: String::new(),
                    });
                }
                let token_type = if lexeme == "static" {
                    TokenType::KwStatic
                } else {
                    TokenType::Identifier
                };
                tokens.push(Token::new(token_type, format!("'{}", lexeme), line, start));
            }
            // Identificadores e palavras reservadas
            'a'..='z' | 'A'..='Z' | '_' => {
                let start = column;
                let mut lexeme = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_alphanumeric() || c == '_' {
                        lexeme.push(c);
                        chars.next();
                        column += 1;
                    } else {
                        break;
                    }
                }
                let token_type = keywords
                    .get(lexeme.as_str())
                    .cloned()
                    .unwrap_or(TokenType::Identifier);
                tokens.push(Token::new(token_type, lexeme, line, start));
            }
            // Números
            '0'..='9' => {
                let start = column;
                let mut lexeme = String::new();
                let mut has_dot = false;
                while let Some(&c) = chars.peek() {
                    if c.is_numeric() {
                        lexeme.push(c);
                        chars.next();
                        column += 1;
                    } else if c == '.' && !has_dot {
                        has_dot = true;
                        lexeme.push(c);
                        chars.next();
                        column += 1;
                    } else {
                        break;
                    }
                }
                let token_type = if has_dot {
                    TokenType::Float
                } else {
                    TokenType::Integer
                };
                tokens.push(Token::new(token_type, lexeme, line, start));
            }
            // Strings
            '"' => {
                let start = column;
                chars.next();
                column += 1;
                let mut lexeme = String::new();
                while let Some(&c) = chars.peek() {
                    if c == '"' {
                        chars.next();
                        column += 1;
                        break;
                    }
                    if c == '\n' {
                        return Err(CompileError {
                            message: "String não pode conter quebra de linha".to_string(),
                            line,
                            column,
                            filename: "".to_string(),
                        });
                    }
                    lexeme.push(c);
                    chars.next();
                    column += 1;
                }
                tokens.push(Token::new(TokenType::StringLiteral, lexeme, line, start));
            }
            // Caracteres
            '\'' => {
                let start = column;
                chars.next();
                column += 1;
                let mut lexeme = String::new();
                if let Some(&c) = chars.peek() {
                    if c == '\'' {
                        return Err(CompileError {
                            message: "Char vazio".to_string(),
                            line,
                            column,
                            filename: "".to_string(),
                        });
                    }
                    lexeme.push(c);
                    chars.next();
                    column += 1;
                    if chars.clone().next() != Some('\'') {
                        return Err(CompileError {
                            message: "Char não fechado".to_string(),
                            line,
                            column,
                            filename: "".to_string(),
                        });
                    }
                    chars.next();
                    column += 1;
                }
                tokens.push(Token::new(TokenType::CharLiteral, lexeme, line, start));
            }
            // Operadores e símbolos
            '(' => {
                chars.next();
                tokens.push(Token::new(TokenType::LParen, "(".to_string(), line, column));
                column += 1;
            }
            ')' => {
                chars.next();
                tokens.push(Token::new(TokenType::RParen, ")".to_string(), line, column));
                column += 1;
            }
            '[' => {
                chars.next();
                tokens.push(Token::new(
                    TokenType::LBracket,
                    "[".to_string(),
                    line,
                    column,
                ));
                column += 1;
            }
            ']' => {
                chars.next();
                tokens.push(Token::new(
                    TokenType::RBracket,
                    "]".to_string(),
                    line,
                    column,
                ));
                column += 1;
            }
            '{' => {
                chars.next();
                tokens.push(Token::new(TokenType::LBrace, "{".to_string(), line, column));
                column += 1;
            }
            '}' => {
                chars.next();
                tokens.push(Token::new(TokenType::RBrace, "}".to_string(), line, column));
                column += 1;
            }
            ',' => {
                chars.next();
                tokens.push(Token::new(TokenType::Comma, ",".to_string(), line, column));
                column += 1;
            }
            '.' => {
                chars.next();
                match chars.clone().next() {
                    Some('.') => {
                        chars.next();
                        match chars.clone().next() {
                            Some('=') => {
                                chars.next();
                                tokens.push(Token::new(
                                    TokenType::DotDotEqual,
                                    "..=".to_string(),
                                    line,
                                    column,
                                ));
                                column += 3;
                            }
                            _ => {
                                tokens.push(Token::new(
                                    TokenType::DotDot,
                                    "..".to_string(),
                                    line,
                                    column,
                                ));
                                column += 2;
                            }
                        }
                    }
                    _ => {
                        tokens.push(Token::new(TokenType::Dot, ".".to_string(), line, column));
                        column += 1;
                    }
                }
            }
            ';' => {
                chars.next();
                tokens.push(Token::new(
                    TokenType::Semicolon,
                    ";".to_string(),
                    line,
                    column,
                ));
                column += 1;
            }
            ':' => {
                chars.next();
                if chars.clone().next() == Some(':') {
                    chars.next();
                    column += 2;
                    tokens.push(Token::new(
                        TokenType::ColonColon,
                        "::".to_string(),
                        line,
                        column - 2,
                    ));
                } else {
                    tokens.push(Token::new(TokenType::Colon, ":".to_string(), line, column));
                    column += 1;
                }
            }
            '?' => {
                chars.next();
                tokens.push(Token::new(
                    TokenType::Question,
                    "?".to_string(),
                    line,
                    column,
                ));
                column += 1;
            }
            '~' => {
                chars.next();
                tokens.push(Token::new(TokenType::Tilde, "~".to_string(), line, column));
                column += 1;
            }
            '#' => {
                chars.next();
                tokens.push(Token::new(TokenType::Hash, "#".to_string(), line, column));
                column += 1;
            }
            '@' => {
                chars.next();
                tokens.push(Token::new(TokenType::At, "@".to_string(), line, column));
                column += 1;
            }
            '$' => {
                chars.next();
                tokens.push(Token::new(TokenType::Dollar, "$".to_string(), line, column));
                column += 1;
            }
            '+' => {
                chars.next();
                match chars.clone().next() {
                    Some('=') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::PlusEqual,
                            "+=".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    _ => {
                        tokens.push(Token::new(TokenType::Plus, "+".to_string(), line, column));
                        column += 1;
                    }
                }
            }
            '-' => {
                chars.next();
                match chars.clone().next() {
                    Some('=') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::MinusEqual,
                            "-=".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    Some('>') => {
                        chars.next();
                        tokens.push(Token::new(TokenType::Arrow, "->".to_string(), line, column));
                        column += 2;
                    }
                    _ => {
                        tokens.push(Token::new(TokenType::Minus, "-".to_string(), line, column));
                        column += 1;
                    }
                }
            }
            '*' => {
                chars.next();
                match chars.clone().next() {
                    Some('=') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::StarEqual,
                            "*=".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    _ => {
                        tokens.push(Token::new(TokenType::Star, "*".to_string(), line, column));
                        column += 1;
                    }
                }
            }
            '/' => {
                chars.next();
                match chars.clone().next() {
                    Some('=') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::SlashEqual,
                            "/=".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    _ => {
                        tokens.push(Token::new(TokenType::Slash, "/".to_string(), line, column));
                        column += 1;
                    }
                }
            }
            '%' => {
                chars.next();
                match chars.clone().next() {
                    Some('=') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::PercentEqual,
                            "%=".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    _ => {
                        tokens.push(Token::new(
                            TokenType::Percent,
                            "%".to_string(),
                            line,
                            column,
                        ));
                        column += 1;
                    }
                }
            }
            '&' => {
                chars.next();
                match chars.clone().next() {
                    Some('=') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::AmpersandEqual,
                            "&=".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    Some('&') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::AndAnd,
                            "&&".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    _ => {
                        tokens.push(Token::new(
                            TokenType::Ampersand,
                            "&".to_string(),
                            line,
                            column,
                        ));
                        column += 1;
                    }
                }
            }
            '|' => {
                chars.next();
                match chars.clone().next() {
                    Some('=') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::PipeEqual,
                            "|=".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    Some('|') => {
                        chars.next();
                        tokens.push(Token::new(TokenType::OrOr, "||".to_string(), line, column));
                        column += 2;
                    }
                    _ => {
                        tokens.push(Token::new(TokenType::Pipe, "|".to_string(), line, column));
                        column += 1;
                    }
                }
            }
            '^' => {
                chars.next();
                match chars.clone().next() {
                    Some('=') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::CaretEqual,
                            "^=".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    _ => {
                        tokens.push(Token::new(TokenType::Caret, "^".to_string(), line, column));
                        column += 1;
                    }
                }
            }
            '<' => {
                chars.next();
                match chars.clone().next() {
                    Some('=') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::LessEqual,
                            "<=".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    Some('<') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::LessLess,
                            "<<".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    _ => {
                        tokens.push(Token::new(TokenType::Less, "<".to_string(), line, column));
                        column += 1;
                    }
                }
            }
            '>' => {
                chars.next();
                match chars.clone().next() {
                    Some('=') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::GreaterEqual,
                            ">=".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    Some('>') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::GreaterGreater,
                            ">>".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    _ => {
                        tokens.push(Token::new(
                            TokenType::Greater,
                            ">".to_string(),
                            line,
                            column,
                        ));
                        column += 1;
                    }
                }
            }
            '=' => {
                chars.next();
                match chars.clone().next() {
                    Some('=') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::EqualEqual,
                            "==".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    Some('>') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::FatArrow,
                            "=>".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    _ => {
                        tokens.push(Token::new(TokenType::Equal, "=".to_string(), line, column));
                        column += 1;
                    }
                }
            }
            '!' => {
                chars.next();
                match chars.clone().next() {
                    Some('=') => {
                        chars.next();
                        tokens.push(Token::new(
                            TokenType::ExclamationEqual,
                            "!=".to_string(),
                            line,
                            column,
                        ));
                        column += 2;
                    }
                    _ => {
                        tokens.push(Token::new(
                            TokenType::Exclamation,
                            "!".to_string(),
                            line,
                            column,
                        ));
                        column += 1;
                    }
                }
            }
            _ => {
                return Err(CompileError {
                    message: format!("Caractere desconhecido: {}", c),
                    line,
                    column,
                    filename: "".to_string(),
                });
            }
        }
    }

    tokens.push(Token::new(TokenType::Eof, "".to_string(), line, column));
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_identifier() {
        let result = tokenize("let x = 42;").unwrap();
        assert_eq!(result[0].type_, TokenType::KwLet);
        assert_eq!(result[1].type_, TokenType::Identifier);
        assert_eq!(result[1].lexeme, "x");
    }

    #[test]
    fn test_tokenize_number() {
        let result = tokenize("let x = 42;").unwrap();
        assert_eq!(result[3].type_, TokenType::Integer);
        assert_eq!(result[3].lexeme, "42");
    }

    #[test]
    fn test_tokenize_string() {
        let result = tokenize("\"Hello, World!\"").unwrap();
        assert_eq!(result[0].type_, TokenType::StringLiteral);
        assert_eq!(result[0].lexeme, "Hello, World!");
    }

    #[test]
    fn test_tokenize_comment() {
        let result = tokenize("// comment\nlet x = 1;").unwrap();
        assert_eq!(result[0].type_, TokenType::KwLet);
    }
}
