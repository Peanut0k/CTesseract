use ct_diagnostics::Diagnostic;
use ct_source::{FileId, Span};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Identifier(String),
    Integer(String),
    Float(String),
    String(String),
    Fn,
    Let,
    Mut,
    Const,
    Comptime,
    Macro,
    Reflect,
    Async,
    Await,
    Return,
    If,
    Else,
    While,
    Loop,
    Break,
    Continue,
    True,
    False,
    Module,
    Import,
    As,
    Unsafe,
    Struct,
    Enum,
    Class,
    Trait,
    Type,
    Interface,
    Where,
    Impl,
    For,
    In,
    Thread,
    Task,
    Channel,
    Atomic,
    Mutex,
    RwLock,
    Send,
    Sync,
    Match,
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,
    Comma,
    Dot,
    Colon,
    Semicolon,
    ColonColon,
    Arrow,
    FatArrow,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Ampersand,
    Pipe,
    Caret,
    Tilde,
    Bang,
    Equal,
    PlusEqual,
    MinusEqual,
    StarEqual,
    SlashEqual,
    PercentEqual,
    EqualEqual,
    BangEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    AndAnd,
    OrOr,
    ShiftLeft,
    ShiftRight,
    Question,
    QuestionQuestion,
    Newline,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Debug, Default)]
pub struct Lexed {
    pub tokens: Vec<Token>,
    pub diagnostics: Vec<Diagnostic>,
}

pub fn lex(file: FileId, source: &str) -> Lexed {
    Lexer {
        file,
        source,
        offset: 0,
        tokens: Vec::new(),
        diagnostics: Vec::new(),
    }
    .run()
}

struct Lexer<'a> {
    file: FileId,
    source: &'a str,
    offset: usize,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
}

impl Lexer<'_> {
    fn run(mut self) -> Lexed {
        while self.offset < self.source.len() {
            let start = self.offset;
            let ch = self.peek_char().expect("offset is within source");
            match ch {
                ' ' | '\t' | '\r' => {
                    self.bump_char();
                }
                '\n' => {
                    self.bump_char();
                    self.push(TokenKind::Newline, start);
                }
                '/' if self.starts_with("//") => self.line_comment(),
                '/' if self.starts_with("/*") => self.block_comment(),
                '"' => self.string_literal(),
                '0'..='9' => self.number(),
                c if is_ident_start(c) => self.identifier(),
                _ => self.punctuation(),
            }
        }
        self.tokens.push(Token {
            kind: TokenKind::Eof,
            span: Span::empty(self.file, self.offset as u32),
        });
        Lexed {
            tokens: self.tokens,
            diagnostics: self.diagnostics,
        }
    }

    fn peek_char(&self) -> Option<char> {
        self.source[self.offset..].chars().next()
    }
    fn bump_char(&mut self) -> Option<char> {
        let ch = self.peek_char()?;
        self.offset += ch.len_utf8();
        Some(ch)
    }
    fn starts_with(&self, text: &str) -> bool {
        self.source[self.offset..].starts_with(text)
    }
    fn push(&mut self, kind: TokenKind, start: usize) {
        self.tokens.push(Token {
            kind,
            span: Span::new(self.file, start as u32, self.offset as u32),
        });
    }
    fn line_comment(&mut self) {
        while let Some(ch) = self.peek_char() {
            if ch == '\n' {
                break;
            }
            self.bump_char();
        }
    }
    fn block_comment(&mut self) {
        let start = self.offset;
        self.offset += 2;
        while self.offset < self.source.len() && !self.starts_with("*/") {
            let position = self.offset;
            if self.bump_char() == Some('\n') {
                self.push(TokenKind::Newline, position);
            }
        }
        if self.starts_with("*/") {
            self.offset += 2;
        } else {
            self.diagnostics.push(Diagnostic::error(
                "CT1001",
                "unterminated block comment",
                Some(Span::new(self.file, start as u32, self.offset as u32)),
            ));
        }
    }
    fn string_literal(&mut self) {
        let start = self.offset;
        self.bump_char();
        let mut value = String::new();
        let mut terminated = false;
        while let Some(ch) = self.peek_char() {
            match ch {
                '"' => {
                    self.bump_char();
                    terminated = true;
                    break;
                }
                '\n' => break,
                '\\' => {
                    self.bump_char();
                    match self.bump_char() {
                        Some('n') => value.push('\n'),
                        Some('r') => value.push('\r'),
                        Some('t') => value.push('\t'),
                        Some('0') => value.push('\0'),
                        Some('\\') => value.push('\\'),
                        Some('"') => value.push('"'),
                        Some(other) => {
                            value.push(other);
                            self.diagnostics.push(Diagnostic::error(
                                "CT1002",
                                format!("unknown string escape: \\{other}"),
                                Some(Span::new(
                                    self.file,
                                    (self.offset - other.len_utf8() - 1) as u32,
                                    self.offset as u32,
                                )),
                            ));
                        }
                        None => break,
                    }
                }
                other => {
                    value.push(other);
                    self.bump_char();
                }
            }
        }
        if !terminated {
            self.diagnostics.push(Diagnostic::error(
                "CT1003",
                "unterminated string literal",
                Some(Span::new(self.file, start as u32, self.offset as u32)),
            ));
        }
        self.push(TokenKind::String(value), start);
    }
    fn number(&mut self) {
        let start = self.offset;
        while matches!(self.peek_char(), Some('0'..='9' | '_')) {
            self.bump_char();
        }
        let mut is_float = false;
        if self.peek_char() == Some('.')
            && self.offset + 1 < self.source.len()
            && self.source[self.offset + 1..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit())
        {
            is_float = true;
            self.bump_char();
            while matches!(self.peek_char(), Some('0'..='9' | '_')) {
                self.bump_char();
            }
        }
        if matches!(self.peek_char(), Some('e' | 'E')) {
            is_float = true;
            self.bump_char();
            if matches!(self.peek_char(), Some('+' | '-')) {
                self.bump_char();
            }
            let exponent_start = self.offset;
            while matches!(self.peek_char(), Some('0'..='9' | '_')) {
                self.bump_char();
            }
            if exponent_start == self.offset {
                self.diagnostics.push(Diagnostic::error(
                    "CT1004",
                    "expected digits in numeric exponent",
                    Some(Span::new(self.file, start as u32, self.offset as u32)),
                ));
            }
        }
        let text = self.source[start..self.offset].to_owned();
        self.push(
            if is_float {
                TokenKind::Float(text)
            } else {
                TokenKind::Integer(text)
            },
            start,
        );
    }
    fn identifier(&mut self) {
        let start = self.offset;
        self.bump_char();
        while self.peek_char().is_some_and(is_ident_continue) {
            self.bump_char();
        }
        let text = &self.source[start..self.offset];
        let kind = match text {
            "fn" => TokenKind::Fn,
            "let" => TokenKind::Let,
            "mut" => TokenKind::Mut,
            "const" => TokenKind::Const,
            "comptime" => TokenKind::Comptime,
            "macro" => TokenKind::Macro,
            "reflect" => TokenKind::Reflect,
            "async" => TokenKind::Async,
            "await" => TokenKind::Await,
            "return" => TokenKind::Return,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "loop" => TokenKind::Loop,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "module" => TokenKind::Module,
            "import" => TokenKind::Import,
            "as" => TokenKind::As,
            "unsafe" => TokenKind::Unsafe,
            "struct" => TokenKind::Struct,
            "enum" => TokenKind::Enum,
            "class" => TokenKind::Class,
            "trait" => TokenKind::Trait,
            "type" => TokenKind::Type,
            "interface" => TokenKind::Interface,
            "impl" => TokenKind::Impl,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            "match" => TokenKind::Match,
            "Thread" => TokenKind::Thread,
            "Task" => TokenKind::Task,
            "Channel" => TokenKind::Channel,
            "Atomic" => TokenKind::Atomic,
            "Mutex" => TokenKind::Mutex,
            "RwLock" => TokenKind::RwLock,
            "Send" => TokenKind::Send,
            "Sync" => TokenKind::Sync,
            "where" => TokenKind::Where,
            _ => TokenKind::Identifier(text.to_owned()),
        };
        self.push(kind, start);
    }
    fn punctuation(&mut self) {
        let start = self.offset;
        let pairs = [
            ("::", TokenKind::ColonColon),
            ("+=", TokenKind::PlusEqual),
            ("-=", TokenKind::MinusEqual),
            ("*=", TokenKind::StarEqual),
            ("/=", TokenKind::SlashEqual),
            ("%=", TokenKind::PercentEqual),
            ("->", TokenKind::Arrow),
            ("=>", TokenKind::FatArrow),
            ("==", TokenKind::EqualEqual),
            ("!=", TokenKind::BangEqual),
            ("<=", TokenKind::LessEqual),
            (">=", TokenKind::GreaterEqual),
            ("&&", TokenKind::AndAnd),
            ("||", TokenKind::OrOr),
            ("<<", TokenKind::ShiftLeft),
            (">>", TokenKind::ShiftRight),
            ("??", TokenKind::QuestionQuestion),
        ];
        for (text, kind) in pairs {
            if self.starts_with(text) {
                self.offset += text.len();
                self.push(kind, start);
                return;
            }
        }
        let kind = match self.bump_char().expect("punctuation exists") {
            '(' => TokenKind::LeftParen,
            ')' => TokenKind::RightParen,
            '{' => TokenKind::LeftBrace,
            '}' => TokenKind::RightBrace,
            '[' => TokenKind::LeftBracket,
            ']' => TokenKind::RightBracket,
            ',' => TokenKind::Comma,
            '.' => TokenKind::Dot,
            ':' => TokenKind::Colon,
            ';' => TokenKind::Semicolon,
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '%' => TokenKind::Percent,
            '&' => TokenKind::Ampersand,
            '|' => TokenKind::Pipe,
            '^' => TokenKind::Caret,
            '~' => TokenKind::Tilde,
            '!' => TokenKind::Bang,
            '=' => TokenKind::Equal,
            '<' => TokenKind::Less,
            '>' => TokenKind::Greater,
            '?' => TokenKind::Question,
            other => {
                self.diagnostics.push(Diagnostic::error(
                    "CT1000",
                    format!("unexpected character: {other}"),
                    Some(Span::new(self.file, start as u32, self.offset as u32)),
                ));
                return;
            }
        };
        self.push(kind, start);
    }
}

fn is_ident_start(ch: char) -> bool {
    ch == '_' || ch.is_alphabetic()
}
fn is_ident_continue(ch: char) -> bool {
    ch == '_' || ch.is_alphanumeric()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lexes_function_tokens_and_preserves_newlines() {
        let result = lex(FileId(0), "fn main() -> i32 {\n  return 42\n}");
        assert!(result.diagnostics.is_empty());
        assert!(matches!(result.tokens[0].kind, TokenKind::Fn));
        assert!(
            result
                .tokens
                .iter()
                .any(|token| matches!(token.kind, TokenKind::Newline))
        );
        assert!(
            result
                .tokens
                .iter()
                .any(|token| matches!(&token.kind, TokenKind::Integer(value) if value == "42"))
        );
    }
    #[test]
    fn recognizes_longest_operators_first() {
        let result = lex(FileId(0), "a == b && c ?? d");
        assert!(
            result
                .tokens
                .iter()
                .any(|token| matches!(token.kind, TokenKind::EqualEqual))
        );
        assert!(
            result
                .tokens
                .iter()
                .any(|token| matches!(token.kind, TokenKind::AndAnd))
        );
        assert!(
            result
                .tokens
                .iter()
                .any(|token| matches!(token.kind, TokenKind::QuestionQuestion))
        );
    }
}
