use super::{Diagnostic, Span};

const MAX_SOURCE_BYTES: usize = 1_048_576;
const MAX_TOKENS: usize = 65_536;
const MAX_NESTING: usize = 128;
const MAX_FUNCTIONS: usize = 256;
const MAX_PARAMETERS: usize = 64;
const MAX_LOCALS: usize = 4_096;
const MAX_EXPRESSION_NODES: usize = 16_384;
const MAX_DIAGNOSTICS: usize = 64;

fn push_lex_diagnostic(diagnostics: &mut Vec<Diagnostic>, item: Diagnostic) {
    if diagnostics.len() < MAX_DIAGNOSTICS {
        diagnostics.push(item);
    } else if diagnostics.len() == MAX_DIAGNOSTICS {
        diagnostics.push(diagnostic(
            "DM9001",
            "diagnostic limit reached; further errors suppressed",
            item.span.unwrap_or(Span { start: 0, end: 0 }),
        ));
    }
}

fn push_v02_diagnostic(diagnostics: &mut Vec<Diagnostic>, item: Diagnostic) {
    if diagnostics.len() < MAX_DIAGNOSTICS {
        diagnostics.push(item);
    } else if diagnostics.len() == MAX_DIAGNOSTICS {
        diagnostics.push(diagnostic(
            "DM9001",
            "diagnostic limit reached; further errors suppressed",
            item.span.unwrap_or(Span { start: 0, end: 0 }),
        ));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    I64,
    Bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Equal,
    NotEqual,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub functions: Vec<Function>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub name_span: Span,
    pub parameters: Vec<Parameter>,
    pub return_type: Type,
    pub body: FunctionBody,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub name_span: Span,
    pub ty: Type,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionBody {
    pub bindings: Vec<LetBinding>,
    pub return_value: Expr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LetBinding {
    pub name: String,
    pub name_span: Span,
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprKind {
    Integer(i64),
    Boolean(bool),
    Name(String),
    Call {
        function: String,
        function_span: Span,
        arguments: Vec<Expr>,
    },
    Negate {
        value: Box<Expr>,
        operator_span: Span,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
        operator_span: Span,
    },
    If {
        condition: Box<Expr>,
        then_value: Box<Expr>,
        else_value: Box<Expr>,
    },
}

fn expression_exceeds_depth(root: &Expr) -> bool {
    let mut pending = vec![(root, 1usize)];
    while let Some((expression, depth)) = pending.pop() {
        if depth > MAX_NESTING {
            return true;
        }
        match &expression.kind {
            ExprKind::Call { arguments, .. } => {
                pending.extend(arguments.iter().map(|argument| (argument, depth + 1)));
            }
            ExprKind::Negate { value, .. } => pending.push((value, depth + 1)),
            ExprKind::Binary { left, right, .. } => {
                pending.push((left, depth + 1));
                pending.push((right, depth + 1));
            }
            ExprKind::If {
                condition,
                then_value,
                else_value,
            } => {
                pending.push((condition, depth + 1));
                pending.push((then_value, depth + 1));
                pending.push((else_value, depth + 1));
            }
            ExprKind::Integer(_) | ExprKind::Boolean(_) | ExprKind::Name(_) => {}
        }
    }
    false
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum TokenKind {
    Fn,
    Let,
    Return,
    I64,
    Bool,
    True,
    False,
    If,
    Else,
    Identifier(String),
    Integer(i64),
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Colon,
    Semicolon,
    Comma,
    Arrow,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Equal,
    EqualEqual,
    BangEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Eof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Token {
    kind: TokenKind,
    span: Span,
}

fn diagnostic(code: &'static str, message: impl Into<String>, span: Span) -> Diagnostic {
    Diagnostic::new(code, message, Some(span))
}

fn lex(source: &str) -> Result<Vec<Token>, Vec<Diagnostic>> {
    let mut chars = source.char_indices().peekable();
    let mut tokens = Vec::new();
    let mut diagnostics = Vec::new();

    if source.len() > MAX_SOURCE_BYTES {
        return Err(vec![diagnostic(
            "DM1003",
            format!("source file exceeds the {MAX_SOURCE_BYTES} byte limit"),
            Span {
                start: 0,
                end: source.len(),
            },
        )]);
    }

    while let Some((start, ch)) = chars.next() {
        if matches!(ch, ' ' | '\t' | '\n' | '\r') {
            continue;
        }

        if ch == '/' && matches!(chars.peek(), Some((_, '/'))) {
            chars.next();
            while let Some((_, next)) = chars.peek().copied() {
                if matches!(next, '\n' | '\r') {
                    break;
                }
                chars.next();
            }
            continue;
        }

        let (kind, end) = if ch.is_ascii_alphabetic() || ch == '_' {
            let mut end = start + ch.len_utf8();
            while let Some((index, next)) = chars.peek().copied() {
                if next.is_ascii_alphanumeric() || next == '_' {
                    chars.next();
                    end = index + next.len_utf8();
                } else {
                    break;
                }
            }
            let word = &source[start..end];
            let kind = match word {
                "fn" => TokenKind::Fn,
                "let" => TokenKind::Let,
                "return" => TokenKind::Return,
                "i64" => TokenKind::I64,
                "bool" => TokenKind::Bool,
                "true" => TokenKind::True,
                "false" => TokenKind::False,
                "if" => TokenKind::If,
                "else" => TokenKind::Else,
                _ => TokenKind::Identifier(word.to_owned()),
            };
            (Some(kind), end)
        } else if ch.is_ascii_digit() {
            let mut end = start + 1;
            while let Some((index, next)) = chars.peek().copied() {
                if next.is_ascii_digit() {
                    chars.next();
                    end = index + 1;
                } else {
                    break;
                }
            }
            let text = &source[start..end];
            match text.parse::<i64>() {
                Ok(value) => (Some(TokenKind::Integer(value)), end),
                Err(_) => {
                    push_lex_diagnostic(
                        &mut diagnostics,
                        diagnostic(
                            "DM1002",
                            format!(
                                "integer literal is outside the supported i64 literal range: {text}"
                            ),
                            Span { start, end },
                        ),
                    );
                    (None, end)
                }
            }
        } else {
            let next = chars.peek().copied();
            match ch {
                '(' => (Some(TokenKind::LeftParen), start + 1),
                ')' => (Some(TokenKind::RightParen), start + 1),
                '{' => (Some(TokenKind::LeftBrace), start + 1),
                '}' => (Some(TokenKind::RightBrace), start + 1),
                ':' => (Some(TokenKind::Colon), start + 1),
                ';' => (Some(TokenKind::Semicolon), start + 1),
                ',' => (Some(TokenKind::Comma), start + 1),
                '+' => (Some(TokenKind::Plus), start + 1),
                '*' => (Some(TokenKind::Star), start + 1),
                '%' => (Some(TokenKind::Percent), start + 1),
                '/' => (Some(TokenKind::Slash), start + 1),
                '-' if matches!(next, Some((_, '>'))) => {
                    let (index, _) = chars.next().unwrap_or((start + 1, '>'));
                    (Some(TokenKind::Arrow), index + 1)
                }
                '-' => (Some(TokenKind::Minus), start + 1),
                '=' if matches!(next, Some((_, '='))) => {
                    let (index, _) = chars.next().unwrap_or((start + 1, '='));
                    (Some(TokenKind::EqualEqual), index + 1)
                }
                '=' => (Some(TokenKind::Equal), start + 1),
                '!' if matches!(next, Some((_, '='))) => {
                    let (index, _) = chars.next().unwrap_or((start + 1, '='));
                    (Some(TokenKind::BangEqual), index + 1)
                }
                '<' if matches!(next, Some((_, '='))) => {
                    let (index, _) = chars.next().unwrap_or((start + 1, '='));
                    (Some(TokenKind::LessEqual), index + 1)
                }
                '<' => (Some(TokenKind::Less), start + 1),
                '>' if matches!(next, Some((_, '='))) => {
                    let (index, _) = chars.next().unwrap_or((start + 1, '='));
                    (Some(TokenKind::GreaterEqual), index + 1)
                }
                '>' => (Some(TokenKind::Greater), start + 1),
                '!' => (None, start + 1),
                _ => (None, start + ch.len_utf8()),
            }
        };

        if let Some(kind) = kind {
            tokens.push(Token {
                kind,
                span: Span { start, end },
            });
            if tokens.len() > MAX_TOKENS {
                return Err(vec![diagnostic(
                    "DM1004",
                    format!("source exceeds the {MAX_TOKENS} token limit"),
                    Span {
                        start,
                        end: source.len(),
                    },
                )]);
            }
        } else if ch == '!' && !matches!(next_char(source, end), Some('=')) {
            push_lex_diagnostic(
                &mut diagnostics,
                diagnostic(
                    "DM1001",
                    "a lone '!' is not a valid v0.2 token",
                    Span { start, end },
                ),
            );
        } else if !ch.is_ascii_digit() {
            push_lex_diagnostic(
                &mut diagnostics,
                diagnostic(
                    "DM1001",
                    format!("invalid character {ch:?}"),
                    Span { start, end },
                ),
            );
        }
    }

    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span {
            start: source.len(),
            end: source.len(),
        },
    });
    Ok(tokens)
}

fn next_char(source: &str, offset: usize) -> Option<char> {
    source.get(offset..)?.chars().next()
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
    nesting: usize,
    expression_nodes: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
            nesting: 0,
            expression_nodes: 0,
        }
    }

    fn current(&self) -> &Token {
        &self.tokens[self.position]
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.position].clone();
        if !matches!(token.kind, TokenKind::Eof) {
            self.position += 1;
        }
        token
    }

    fn error(&self, message: impl Into<String>) -> Diagnostic {
        diagnostic("DM2001", message, self.current().span)
    }

    fn limit_error(&self, message: impl Into<String>) -> Diagnostic {
        diagnostic("DM1005", message, self.current().span)
    }

    fn expect(&mut self, expected: TokenKind, description: &str) -> Result<Token, Diagnostic> {
        if std::mem::discriminant(&self.current().kind) == std::mem::discriminant(&expected) {
            Ok(self.advance())
        } else {
            Err(self.error(format!("expected {description}")))
        }
    }

    fn identifier(&mut self) -> Result<(String, Span), Diagnostic> {
        match self.current().kind.clone() {
            TokenKind::Identifier(name) => {
                let token = self.advance();
                Ok((name, token.span))
            }
            _ => Err(self.error("expected an identifier")),
        }
    }

    fn parse_type(&mut self) -> Result<Type, Diagnostic> {
        match self.current().kind {
            TokenKind::I64 => {
                self.advance();
                Ok(Type::I64)
            }
            TokenKind::Bool => {
                self.advance();
                Ok(Type::Bool)
            }
            _ => Err(self.error("expected type 'i64' or 'bool'")),
        }
    }

    fn synchronize_to_function(&mut self) {
        while !matches!(self.current().kind, TokenKind::Fn | TokenKind::Eof) {
            self.advance();
        }
    }

    fn parse_program(&mut self) -> Result<Program, Vec<Diagnostic>> {
        let mut functions = Vec::new();
        let mut diagnostics = Vec::new();
        let mut function_declarations = 0usize;

        while matches!(self.current().kind, TokenKind::Fn) {
            if function_declarations >= MAX_FUNCTIONS {
                push_v02_diagnostic(
                    &mut diagnostics,
                    self.limit_error(format!(
                        "function declaration limit ({MAX_FUNCTIONS}) exceeded"
                    )),
                );
                break;
            }

            function_declarations += 1;
            match self.parse_function() {
                Ok(function) => functions.push(function),
                Err(error) => {
                    push_v02_diagnostic(&mut diagnostics, error);
                    if diagnostics.len() > MAX_DIAGNOSTICS {
                        break;
                    }
                    self.synchronize_to_function();
                }
            }

            if diagnostics.len() > MAX_DIAGNOSTICS {
                break;
            }
        }

        if diagnostics.len() <= MAX_DIAGNOSTICS
            && !matches!(self.current().kind, TokenKind::Eof)
            && !matches!(self.current().kind, TokenKind::Fn)
        {
            push_v02_diagnostic(
                &mut diagnostics,
                self.error("expected a function declaration or end of file"),
            );
        }

        if functions.is_empty() && diagnostics.is_empty() {
            push_v02_diagnostic(
                &mut diagnostics,
                self.error("a v0.2 source file must contain at least one function"),
            );
        }

        if diagnostics.is_empty() {
            Ok(Program { functions })
        } else {
            Err(diagnostics)
        }
    }

    fn parse_function(&mut self) -> Result<Function, Diagnostic> {
        let start = self.expect(TokenKind::Fn, "'fn'")?.span;
        let (name, name_span) = self.identifier()?;
        self.expect(TokenKind::LeftParen, "'('")?;
        let mut parameters = Vec::new();
        if !matches!(self.current().kind, TokenKind::RightParen) {
            loop {
                if parameters.len() >= MAX_PARAMETERS {
                    return Err(
                        self.limit_error(format!("parameter limit ({MAX_PARAMETERS}) exceeded"))
                    );
                }
                let (parameter_name, parameter_span) = self.identifier()?;
                self.expect(TokenKind::Colon, "':' after parameter name")?;
                let ty = self.parse_type()?;
                parameters.push(Parameter {
                    name: parameter_name,
                    name_span: parameter_span,
                    ty,
                });
                if !matches!(self.current().kind, TokenKind::Comma) {
                    break;
                }
                self.advance();
            }
        }
        self.expect(TokenKind::RightParen, "')' after parameters")?;
        self.expect(TokenKind::Arrow, "'->'")?;
        let return_type = self.parse_type()?;
        let body = self.parse_function_body(parameters.len())?;
        let span = Span {
            start: start.start,
            end: body
                .return_value
                .span
                .end
                .max(self.tokens[self.position - 1].span.end),
        };
        Ok(Function {
            name,
            name_span,
            parameters,
            return_type,
            body,
            span,
        })
    }

    fn parse_function_body(&mut self, parameter_count: usize) -> Result<FunctionBody, Diagnostic> {
        self.expect(TokenKind::LeftBrace, "'{' before function body")?;
        let mut bindings = Vec::new();
        while matches!(self.current().kind, TokenKind::Let) {
            if parameter_count + bindings.len() >= MAX_LOCALS {
                return Err(self.limit_error(format!(
                    "local binding limit ({MAX_LOCALS}, including parameters) exceeded"
                )));
            }
            bindings.push(self.parse_let()?);
        }
        if matches!(self.current().kind, TokenKind::RightBrace) {
            return Err(diagnostic(
                "DM2002",
                "function body must end with a return statement",
                self.current().span,
            ));
        }
        self.expect(TokenKind::Return, "'return' after local declarations")?;
        let return_value = self.parse_expression(0)?;
        self.expect(TokenKind::Semicolon, "';' after return expression")?;
        self.expect(TokenKind::RightBrace, "'}' after function body")?;
        Ok(FunctionBody {
            bindings,
            return_value,
        })
    }

    fn parse_let(&mut self) -> Result<LetBinding, Diagnostic> {
        let start = self.expect(TokenKind::Let, "'let'")?.span;
        let (name, name_span) = self.identifier()?;
        self.expect(TokenKind::Equal, "'=' after local name")?;
        let value = self.parse_expression(0)?;
        let end = self
            .expect(TokenKind::Semicolon, "';' after local binding")?
            .span;
        Ok(LetBinding {
            name,
            name_span,
            value,
            span: Span {
                start: start.start,
                end: end.end,
            },
        })
    }

    fn parse_expression(&mut self, min_binding_power: u8) -> Result<Expr, Diagnostic> {
        if self.nesting >= MAX_NESTING {
            return Err(
                self.limit_error(format!("expression nesting limit ({MAX_NESTING}) exceeded"))
            );
        }
        self.nesting += 1;
        let result = self.parse_expression_inner(min_binding_power);
        self.nesting -= 1;
        if let Ok(expression) = &result {
            if expression_exceeds_depth(expression) {
                return Err(self.limit_error(format!(
                    "expression tree depth limit ({MAX_NESTING}) exceeded"
                )));
            }
        }
        result
    }

    fn record_node(&mut self) -> Result<(), Diagnostic> {
        if self.expression_nodes >= MAX_EXPRESSION_NODES {
            return Err(self.limit_error(format!(
                "expression node limit ({MAX_EXPRESSION_NODES}) exceeded"
            )));
        }
        self.expression_nodes += 1;
        Ok(())
    }

    fn parse_expression_inner(&mut self, min_binding_power: u8) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_prefix()?;
        let mut seen_non_associative = [false; 2];
        // Left-associative operators build a left-deep tree without recursive
        // parser calls, so bound this depth separately from parser recursion.
        let mut operator_count = 0usize;

        loop {
            let (op, left_bp, right_bp, non_associative) = match self.current().kind {
                TokenKind::EqualEqual => (BinaryOp::Equal, 1, 2, true),
                TokenKind::BangEqual => (BinaryOp::NotEqual, 1, 2, true),
                TokenKind::Less => (BinaryOp::Less, 2, 3, true),
                TokenKind::LessEqual => (BinaryOp::LessEqual, 2, 3, true),
                TokenKind::Greater => (BinaryOp::Greater, 2, 3, true),
                TokenKind::GreaterEqual => (BinaryOp::GreaterEqual, 2, 3, true),
                TokenKind::Plus => (BinaryOp::Add, 3, 4, false),
                TokenKind::Minus => (BinaryOp::Subtract, 3, 4, false),
                TokenKind::Star => (BinaryOp::Multiply, 4, 5, false),
                TokenKind::Slash => (BinaryOp::Divide, 4, 5, false),
                TokenKind::Percent => (BinaryOp::Remainder, 4, 5, false),
                _ => break,
            };
            if left_bp < min_binding_power {
                break;
            }
            if non_associative {
                let level = if left_bp == 1 { 0 } else { 1 };
                if seen_non_associative[level] {
                    return Err(self.error(
                        "comparison and equality operators cannot be chained without parentheses",
                    ));
                }
                seen_non_associative[level] = true;
            }
            operator_count += 1;
            if operator_count >= MAX_NESTING {
                return Err(self.limit_error(format!(
                    "expression tree depth limit ({MAX_NESTING}) exceeded"
                )));
            }
            self.record_node()?;
            let operator_span = self.advance().span;
            let right = self.parse_expression(right_bp)?;
            let span = Span {
                start: left.span.start,
                end: right.span.end,
            };
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                    operator_span,
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_prefix(&mut self) -> Result<Expr, Diagnostic> {
        if matches!(self.current().kind, TokenKind::Minus) {
            self.record_node()?;
            let operator = self.advance();
            let value = self.parse_primary()?;
            return Ok(Expr {
                span: Span {
                    start: operator.span.start,
                    end: value.span.end,
                },
                kind: ExprKind::Negate {
                    value: Box::new(value),
                    operator_span: operator.span,
                },
            });
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, Diagnostic> {
        match self.current().kind.clone() {
            TokenKind::Integer(value) => {
                self.record_node()?;
                let token = self.advance();
                Ok(Expr { kind: ExprKind::Integer(value), span: token.span })
            }
            TokenKind::True | TokenKind::False => {
                self.record_node()?;
                let token = self.advance();
                Ok(Expr {
                    kind: ExprKind::Boolean(matches!(token.kind, TokenKind::True)),
                    span: token.span,
                })
            }
            TokenKind::Identifier(name) => {
                self.record_node()?;
                let token = self.advance();
                if matches!(self.current().kind, TokenKind::LeftParen) {
                    self.advance();
                    let mut arguments = Vec::new();
                    if !matches!(self.current().kind, TokenKind::RightParen) {
                        loop {
                            arguments.push(self.parse_expression(0)?);
                            if !matches!(self.current().kind, TokenKind::Comma) {
                                break;
                            }
                            self.advance();
                        }
                    }
                    let close = self.expect(TokenKind::RightParen, "')' after call arguments")?;
                    Ok(Expr {
                        kind: ExprKind::Call {
                            function: name,
                            function_span: token.span,
                            arguments,
                        },
                        span: Span { start: token.span.start, end: close.span.end },
                    })
                } else {
                    Ok(Expr { kind: ExprKind::Name(name), span: token.span })
                }
            }
            TokenKind::LeftParen => {
                let open = self.advance();
                let expression = self.parse_expression(0)?;
                let close = self.expect(TokenKind::RightParen, "')'")?;
                Ok(Expr {
                    span: Span { start: open.span.start, end: close.span.end },
                    ..expression
                })
            }
            TokenKind::If => self.parse_if_expression(),
            _ => Err(self.error("expected an integer, boolean, identifier, call, parenthesized expression, or if expression")),
        }
    }

    fn parse_if_expression(&mut self) -> Result<Expr, Diagnostic> {
        self.record_node()?;
        let start = self.expect(TokenKind::If, "'if'")?.span;
        let condition = self.parse_expression(0)?;
        self.expect(
            TokenKind::LeftBrace,
            "'{' before conditional then-expression",
        )?;
        let then_value = self.parse_expression(0)?;
        self.expect(
            TokenKind::RightBrace,
            "'}' after conditional then-expression",
        )?;
        self.expect(TokenKind::Else, "'else' after conditional then-expression")?;
        self.expect(
            TokenKind::LeftBrace,
            "'{' before conditional else-expression",
        )?;
        let else_value = self.parse_expression(0)?;
        let end = self
            .expect(
                TokenKind::RightBrace,
                "'}' after conditional else-expression",
            )?
            .span;
        Ok(Expr {
            kind: ExprKind::If {
                condition: Box::new(condition),
                then_value: Box::new(then_value),
                else_value: Box::new(else_value),
            },
            span: Span {
                start: start.start,
                end: end.end,
            },
        })
    }
}

/// Parse a DM-LANG-0.2 source file into its syntax tree.
///
/// This is the syntax-only frontend stage. Name resolution, type checking, IR
/// verification, and execution are added in subsequent v0.2 implementation steps.
pub fn parse(source: &str) -> Result<Program, Vec<Diagnostic>> {
    let tokens = lex(source)?;
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parser_recovers_at_function_boundaries_and_reports_multiple_errors() {
        let source = concat!(
            "fn broken_one() -> i64 { return ; } ",
            "fn broken_two(value: i64) -> i64 { return value + ; } ",
            "fn main() -> i64 { return 42; }"
        );
        let errors = parse(source).expect_err("both malformed functions must be reported");
        assert_eq!(errors.len(), 2);
        assert!(errors.iter().all(|error| error.code == "DM2001"));
        assert!(errors[0].span.unwrap().start < errors[1].span.unwrap().start);
    }

    #[test]
    fn parser_caps_recovered_diagnostics_and_emits_one_suppression_notice() {
        let mut source = String::new();
        for index in 0..(MAX_DIAGNOSTICS + 10) {
            source.push_str(&format!("fn broken_{index}() -> i64 {{ return ; }} "));
        }
        source.push_str("fn main() -> i64 { return 0; }");

        let errors = parse(&source).expect_err("malformed functions must be rejected");
        assert_eq!(errors.len(), MAX_DIAGNOSTICS + 1);
        assert_eq!(errors[MAX_DIAGNOSTICS].code, "DM9001");
        assert_eq!(
            errors.iter().filter(|error| error.code == "DM9001").count(),
            1
        );
        let suppression_span = errors[MAX_DIAGNOSTICS].span.unwrap();
        assert_eq!(&source[suppression_span.start..suppression_span.end], ";");
    }

    #[test]
    fn conditional_branches_reject_statements_and_multiple_expressions() {
        let cases = [
            "fn main() -> i64 { return if true { let value = 1; value } else { 0 }; }",
            "fn main() -> i64 { return if true { return 1; } else { 0 }; }",
            "fn main() -> i64 { return if true { 1 2 } else { 0 }; }",
        ];

        for source in cases {
            let errors = parse(source).expect_err("conditional branches contain invalid syntax");
            assert_eq!(errors[0].code, "DM2001", "wrong code for {source}");
        }
    }

    #[test]
    fn parses_multiple_functions_and_typed_parameters() {
        let program = parse(
            "fn main() -> i64 { return sum(20, 22); } fn sum(a: i64, b: i64) -> i64 { return a + b; }",
        )
        .unwrap();
        assert_eq!(program.functions.len(), 2);
        assert_eq!(program.functions[1].parameters.len(), 2);
        assert_eq!(program.functions[1].parameters[0].ty, Type::I64);
    }

    #[test]
    fn parses_boolean_values_and_return_types() {
        let program = parse("fn check(value: bool) -> bool { return value; } fn main() -> i64 { return if check(true) { 1 } else { 0 }; }").unwrap();
        assert_eq!(program.functions[0].return_type, Type::Bool);
        assert!(matches!(
            program.functions[1].body.return_value.kind,
            ExprKind::If { .. }
        ));
    }

    #[test]
    fn parses_direct_calls_and_nested_conditionals() {
        let program = parse("fn main() -> i64 { return if true { choose(1, 2) } else { if false { 3 } else { 4 } }; } fn choose(a: i64, b: i64) -> i64 { return a + b; }").unwrap();
        assert!(matches!(
            program.functions[0].body.return_value.kind,
            ExprKind::If { .. }
        ));
    }

    #[test]
    fn parses_all_comparison_and_equality_operators() {
        for operator in ["<", "<=", ">", ">=", "==", "!="] {
            let source =
                format!("fn main() -> i64 {{ return if 1 {operator} 2 {{ 1 }} else {{ 0 }}; }}");
            assert!(parse(&source).is_ok(), "failed to parse {operator}");
        }
    }

    #[test]
    fn rejects_chained_comparisons_and_equalities() {
        for expression in [
            "1 < 2 < 3",
            "1 == 2 == 3",
            "1 < 2 == 3 == false",
            "true == 2 < 3 == false",
        ] {
            let source =
                format!("fn main() -> i64 {{ return if {expression} {{ 1 }} else {{ 0 }}; }}");
            assert_eq!(parse(&source).unwrap_err()[0].code, "DM2001");
        }
    }

    #[test]
    fn allows_mixed_precedence_comparison_and_equality() {
        assert!(parse("fn main() -> i64 { return if 1 < 2 == true { 1 } else { 0 }; }").is_ok());
        assert!(parse("fn main() -> i64 { return if true == 2 < 3 { 1 } else { 0 }; }").is_ok());
        assert!(
            parse("fn main() -> i64 { return if (1 < 2) == (2 < 3) { 1 } else { 0 }; }").is_ok()
        );
    }

    #[test]
    fn parses_left_associative_arithmetic() {
        let program = parse("fn main() -> i64 { return 20 - 5 - 3; }").unwrap();
        let expression = &program.functions[0].body.return_value;
        assert!(matches!(
            expression.kind,
            ExprKind::Binary {
                op: BinaryOp::Subtract,
                ..
            }
        ));
    }

    #[test]
    fn rejects_excluded_logic_mutation_nested_functions_and_indirect_calls() {
        let logical_operators = [
            "fn main() -> i64 { return if true && false { 1 } else { 0 }; }",
            "fn main() -> i64 { return if true || false { 1 } else { 0 }; }",
        ];
        for source in logical_operators {
            assert_eq!(parse(source).unwrap_err()[0].code, "DM1001");
        }

        let unsupported_statements = [
            "fn main() -> i64 { fn nested() -> i64 { return 1; } return 0; }",
            "fn main() -> i64 { let value = 1; value = 2; return value; }",
            "fn helper() -> i64 { return 1; } fn main() -> i64 { return (helper)(); }",
        ];
        for source in unsupported_statements {
            assert_eq!(parse(source).unwrap_err()[0].code, "DM2001");
        }

        let function_value = "fn helper() -> i64 { return 1; } fn main() -> i64 { return helper; }";
        assert_eq!(compile(function_value).unwrap_err()[0].code, "DM3003");
    }

    #[test]
    fn rejects_lone_bang_and_accepts_not_equal() {
        assert_eq!(
            parse("fn main() -> i64 { return if !true { 1 } else { 0 }; }").unwrap_err()[0].code,
            "DM1001"
        );
        assert!(parse("fn main() -> i64 { return if 1 != 2 { 1 } else { 0 }; }").is_ok());
    }

    #[test]
    fn v02_lexer_preserves_utf8_spans_and_accepts_crlf_tabs_and_unicode_comments() {
        let source = "// café — comment\r\nfn main() -> i64 {\r\n\treturn 42;\r\n}";
        assert!(parse(source).is_ok());

        let invalid = "fn main() -> i64 { return café; }";
        let errors = parse(invalid).unwrap_err();
        let invalid_character = errors.iter().find(|error| error.code == "DM1001").unwrap();
        let span = invalid_character
            .span
            .expect("invalid UTF-8 character needs a span");
        assert_eq!(&invalid[span.start..span.end], "é");
        assert_eq!(span.start, invalid.find('é').unwrap());
    }

    #[test]
    fn lexical_resource_diagnostics_report_exact_primary_spans() {
        let literal = "9223372036854775808";
        let source = format!("fn main() -> i64 {{ return {literal}; }}");
        let integer_error = parse(&source).unwrap_err();
        assert_eq!(integer_error[0].code, "DM1002");
        let integer_span = integer_error[0].span.unwrap();
        assert_eq!(&source[integer_span.start..integer_span.end], literal);

        let oversized_source = " ".repeat(MAX_SOURCE_BYTES + 1);
        let source_error = parse(&oversized_source).unwrap_err();
        assert_eq!(source_error[0].code, "DM1003");
        let source_span = source_error[0].span.unwrap();
        assert_eq!(source_span.start, 0);
        assert_eq!(source_span.end, oversized_source.len());
        assert_eq!(
            &oversized_source[source_span.start..source_span.end],
            oversized_source
        );

        let token_source = "1 ".repeat(MAX_TOKENS + 1);
        let token_error = parse(&token_source).unwrap_err();
        assert_eq!(token_error[0].code, "DM1004");
        let token_span = token_error[0].span.unwrap();
        let excess_token_start = token_source.match_indices('1').nth(MAX_TOKENS).unwrap().0;
        assert_eq!(token_span.start, excess_token_start);
        assert_eq!(token_span.end, token_source.len());
    }

    #[test]
    fn v02_lexer_caps_diagnostics_and_reports_one_suppression_notice() {
        let source = format!("{} fn main() -> i64 {{ return 42; }}", "@".repeat(80));
        let errors = parse(&source).unwrap_err();
        assert_eq!(errors.len(), MAX_DIAGNOSTICS + 1);
        assert!(
            errors[..MAX_DIAGNOSTICS]
                .iter()
                .all(|error| error.code == "DM1001")
        );
        assert_eq!(errors[MAX_DIAGNOSTICS].code, "DM9001");
        let suppression_span = errors[MAX_DIAGNOSTICS].span.unwrap();
        assert_eq!(&source[suppression_span.start..suppression_span.end], "@");
        assert_eq!(suppression_span.start, MAX_DIAGNOSTICS);
    }

    #[test]
    fn enforces_function_parameter_and_local_limits() {
        let many_functions = format!(
            "{}fn main() -> i64 {{ return 0; }}",
            "fn f() -> i64 { return 0; }".repeat(MAX_FUNCTIONS)
        );
        assert_eq!(parse(&many_functions).unwrap_err()[0].code, "DM1005");

        let params = (0..=MAX_PARAMETERS)
            .map(|i| format!("p{i}: i64"))
            .collect::<Vec<_>>()
            .join(", ");
        let source = format!("fn main({params}) -> i64 {{ return 0; }}");
        assert_eq!(parse(&source).unwrap_err()[0].code, "DM1005");

        let locals = (0..=MAX_LOCALS)
            .map(|i| format!("let v{i} = 0;"))
            .collect::<String>();
        let source = format!("fn main() -> i64 {{ {locals} return 0; }}");
        assert_eq!(parse(&source).unwrap_err()[0].code, "DM1005");
    }

    #[test]
    fn parser_counts_expression_nodes_across_the_compilation_unit() {
        fn balanced_sum(leaves: usize) -> String {
            if leaves == 1 {
                return "1".to_owned();
            }
            let left_leaves = leaves / 2;
            format!(
                "({} + {})",
                balanced_sum(left_leaves),
                balanced_sum(leaves - left_leaves)
            )
        }

        let expression = balanced_sum(MAX_EXPRESSION_NODES / 4 + 1);
        let one_function = format!("fn main() -> i64 {{ return {expression}; }}");
        assert!(parse(&one_function).is_ok());

        let two_functions = format!(
            "fn main() -> i64 {{ return {expression}; }} fn helper() -> i64 {{ return {expression}; }}"
        );
        assert_eq!(parse(&two_functions).unwrap_err()[0].code, "DM1005");
    }

    #[test]
    fn parser_counts_parameters_toward_the_per_function_local_limit() {
        let parameters = (0..MAX_PARAMETERS)
            .map(|index| format!("p{index}: i64"))
            .collect::<Vec<_>>()
            .join(", ");
        let local_count = MAX_LOCALS - MAX_PARAMETERS + 1;
        let locals = (0..local_count)
            .map(|index| format!("let v{index} = 0;"))
            .collect::<String>();
        let source = format!(
            "fn helper({parameters}) -> i64 {{ {locals} return 0; }} fn main() -> i64 {{ return 0; }}"
        );

        let errors = parse(&source).unwrap_err();
        assert_eq!(errors[0].code, "DM1005");
        let span = errors[0].span.unwrap();
        assert_eq!(&source[span.start..span.end], "let");
        let excess_let = source
            .match_indices("let")
            .nth(MAX_LOCALS - MAX_PARAMETERS)
            .unwrap()
            .0;
        assert_eq!(span.start, excess_let);
    }

    #[test]
    fn structural_resource_limit_diagnostics_point_to_the_excess_token() {
        let declarations = "fn f() -> i64 { return 0; }".repeat(MAX_FUNCTIONS);
        let function_source = format!("{declarations}fn main() -> i64 {{ return 0; }}");
        let function_error = parse(&function_source).unwrap_err();
        assert_eq!(function_error[0].code, "DM1005");
        let function_span = function_error[0].span.unwrap();
        assert_eq!(
            &function_source[function_span.start..function_span.end],
            "fn"
        );

        let parameters = (0..=MAX_PARAMETERS)
            .map(|index| format!("p{index}: i64"))
            .collect::<Vec<_>>()
            .join(", ");
        let parameter_source = format!("fn main({parameters}) -> i64 {{ return 0; }}");
        let parameter_error = parse(&parameter_source).unwrap_err();
        assert_eq!(parameter_error[0].code, "DM1005");
        let parameter_span = parameter_error[0].span.unwrap();
        assert_eq!(
            &parameter_source[parameter_span.start..parameter_span.end],
            "p64"
        );

        let locals = (0..=MAX_LOCALS)
            .map(|index| format!("let v{index} = 0;"))
            .collect::<String>();
        let local_source = format!("fn main() -> i64 {{ {locals} return 0; }}");
        let local_error = parse(&local_source).unwrap_err();
        assert_eq!(local_error[0].code, "DM1005");
        let local_span = local_error[0].span.unwrap();
        assert_eq!(&local_source[local_span.start..local_span.end], "let");
    }

    #[test]
    fn enforces_expression_node_limit_with_a_balanced_tree_and_reports_its_span() {
        fn balanced_sum(leaves: usize) -> String {
            if leaves == 1 {
                return "1".to_owned();
            }
            let left_leaves = leaves / 2;
            format!(
                "({} + {})",
                balanced_sum(left_leaves),
                balanced_sum(leaves - left_leaves)
            )
        }

        let leaves = (MAX_EXPRESSION_NODES + 2) / 2;
        let expression = balanced_sum(leaves);
        let source = format!("fn main() -> i64 {{ return {expression}; }}");
        let errors = parse(&source).unwrap_err();
        assert_eq!(errors[0].code, "DM1005");
        let span = errors[0].span.unwrap();
        assert_eq!(span.end - span.start, 1);
        assert!(matches!(&source[span.start..span.end], "1" | "+"));
    }

    #[test]
    fn rejects_left_deep_expression_trees_beyond_the_nesting_limit() {
        let at_limit = (0..MAX_NESTING)
            .map(|_| "1")
            .collect::<Vec<_>>()
            .join(" + ");
        let accepted = format!("fn main() -> i64 {{ return {at_limit}; }}");
        assert!(parse(&accepted).is_ok());

        let over_limit = (0..=MAX_NESTING)
            .map(|_| "1")
            .collect::<Vec<_>>()
            .join(" + ");
        let rejected = format!("fn main() -> i64 {{ return {over_limit}; }}");
        assert_eq!(parse(&rejected).unwrap_err()[0].code, "DM1005");
    }

    #[test]
    fn rejects_expression_depth_combined_across_precedence_levels() {
        let expression = format!(
            "{}1{}",
            "1 * ".repeat(MAX_NESTING / 2),
            " + 1".repeat(MAX_NESTING / 2)
        );
        let source = format!("fn main() -> i64 {{ return {expression}; }}");
        assert_eq!(parse(&source).unwrap_err()[0].code, "DM1005");
    }

    #[test]
    fn enforces_source_token_and_nesting_limits() {
        assert_eq!(
            parse(&" ".repeat(MAX_SOURCE_BYTES + 1)).unwrap_err()[0].code,
            "DM1003"
        );
        let source = format!(
            "fn main() -> i64 {{ return {}; }}",
            "1+".repeat(MAX_TOKENS / 2)
        );
        assert_eq!(parse(&source).unwrap_err()[0].code, "DM1004");
        let source = format!(
            "fn main() -> i64 {{ return {}1{}; }}",
            "(".repeat(MAX_NESTING + 1),
            ")".repeat(MAX_NESTING + 1)
        );
        let errors = parse(&source).unwrap_err();
        assert_eq!(errors[0].code, "DM1005");
        let span = errors[0].span.unwrap();
        let expression_start = source.find("return ").unwrap() + "return ".len();
        assert_eq!(span.start, expression_start + MAX_NESTING);
        assert_eq!(&source[span.start..span.end], "(");
    }

    #[test]
    fn malformed_function_syntax_reports_exact_primary_token_spans() {
        let cases = [
            ("fn () -> i64 { return 0; }", "DM2001", "("),
            ("fn main( -> i64 { return 0; }", "DM2001", "->"),
            (
                "fn main(value i64) -> i64 { return value; }",
                "DM2001",
                "i64",
            ),
            ("fn main(value: f64) -> i64 { return 0; }", "DM2001", "f64"),
            ("fn main() i64 { return 0; }", "DM2001", "i64"),
            ("fn main() -> i64 { return 0 }", "DM2001", "}"),
            ("fn main() -> i64 { }", "DM2002", "}"),
        ];

        for (source, expected_code, expected_token) in cases {
            let errors = parse(source).expect_err("malformed source must be rejected");
            assert_eq!(errors[0].code, expected_code, "wrong code for {source}");
            let span = errors[0]
                .span
                .expect("malformed syntax must identify its primary token");
            assert_eq!(
                &source[span.start..span.end],
                expected_token,
                "wrong primary span for {source}"
            );
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedProgram {
    pub functions: Vec<TypedFunction>,
    pub entry_function: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedFunction {
    pub name: String,
    pub parameters: Vec<TypedParameter>,
    pub return_type: Type,
    pub bindings: Vec<TypedBinding>,
    pub local_types: Vec<Type>,
    pub return_value: TypedExpr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedParameter {
    pub name: String,
    pub slot: usize,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedBinding {
    pub name: String,
    pub slot: usize,
    pub ty: Type,
    pub value: TypedExpr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedExpr {
    pub kind: TypedExprKind,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypedExprKind {
    I64(i64),
    Bool(bool),
    Local(usize),
    Call {
        function_index: usize,
        arguments: Vec<TypedExpr>,
    },
    Negate {
        value: Box<TypedExpr>,
        operator_span: Span,
    },
    Binary {
        op: BinaryOp,
        left: Box<TypedExpr>,
        right: Box<TypedExpr>,
        operator_span: Span,
    },
    If {
        condition: Box<TypedExpr>,
        then_value: Box<TypedExpr>,
        else_value: Box<TypedExpr>,
    },
}

#[derive(Debug, Clone)]
struct FunctionSignature {
    parameter_types: Vec<Type>,
    return_type: Type,
}

fn semantic_error(code: &'static str, message: impl Into<String>, span: Span) -> Diagnostic {
    diagnostic(code, message, span)
}

fn mismatch(expected: Type, actual: Type, span: Span, context: &str) -> Diagnostic {
    semantic_error(
        "DM3009",
        format!("{context} expects {expected:?}, found {actual:?}"),
        span,
    )
}

fn resolve_typed_expression(
    expression: &Expr,
    names: &std::collections::HashMap<String, (usize, Type)>,
    function_names: &std::collections::HashMap<String, usize>,
    signatures: &[FunctionSignature],
) -> Result<TypedExpr, Diagnostic> {
    let (kind, ty) = match &expression.kind {
        ExprKind::Integer(value) => (TypedExprKind::I64(*value), Type::I64),
        ExprKind::Boolean(value) => (TypedExprKind::Bool(*value), Type::Bool),
        ExprKind::Name(name) => {
            let (slot, ty) = names.get(name).copied().ok_or_else(|| {
                semantic_error(
                    "DM3003",
                    format!("unresolved identifier '{name}'"),
                    expression.span,
                )
            })?;
            (TypedExprKind::Local(slot), ty)
        }
        ExprKind::Call {
            function,
            function_span,
            arguments,
        } => {
            let function_index = function_names.get(function).copied().ok_or_else(|| {
                semantic_error(
                    "DM3007",
                    format!("unknown function '{function}'"),
                    *function_span,
                )
            })?;
            let signature = &signatures[function_index];
            if arguments.len() != signature.parameter_types.len() {
                return Err(semantic_error(
                    "DM3008",
                    format!(
                        "function '{function}' expects {} arguments, found {}",
                        signature.parameter_types.len(),
                        arguments.len()
                    ),
                    *function_span,
                ));
            }
            let mut typed_arguments = Vec::with_capacity(arguments.len());
            for (argument, expected) in arguments.iter().zip(&signature.parameter_types) {
                let typed = resolve_typed_expression(argument, names, function_names, signatures)?;
                if typed.ty != *expected {
                    return Err(mismatch(
                        *expected,
                        typed.ty,
                        typed.span,
                        "function argument",
                    ));
                }
                typed_arguments.push(typed);
            }
            (
                TypedExprKind::Call {
                    function_index,
                    arguments: typed_arguments,
                },
                signature.return_type,
            )
        }
        ExprKind::Negate {
            value,
            operator_span,
        } => {
            let value = resolve_typed_expression(value, names, function_names, signatures)?;
            if value.ty != Type::I64 {
                return Err(mismatch(
                    Type::I64,
                    value.ty,
                    *operator_span,
                    "unary negation",
                ));
            }
            (
                TypedExprKind::Negate {
                    value: Box::new(value),
                    operator_span: *operator_span,
                },
                Type::I64,
            )
        }
        ExprKind::Binary {
            op,
            left,
            right,
            operator_span,
        } => {
            let left = resolve_typed_expression(left, names, function_names, signatures)?;
            let right = resolve_typed_expression(right, names, function_names, signatures)?;
            let result_type = match op {
                BinaryOp::Add
                | BinaryOp::Subtract
                | BinaryOp::Multiply
                | BinaryOp::Divide
                | BinaryOp::Remainder => {
                    if left.ty != Type::I64 {
                        return Err(mismatch(
                            Type::I64,
                            left.ty,
                            left.span,
                            "arithmetic operator",
                        ));
                    }
                    if right.ty != Type::I64 {
                        return Err(mismatch(
                            Type::I64,
                            right.ty,
                            right.span,
                            "arithmetic operator",
                        ));
                    }
                    Type::I64
                }
                BinaryOp::Less
                | BinaryOp::LessEqual
                | BinaryOp::Greater
                | BinaryOp::GreaterEqual => {
                    if left.ty != Type::I64 {
                        return Err(mismatch(
                            Type::I64,
                            left.ty,
                            left.span,
                            "ordered comparison",
                        ));
                    }
                    if right.ty != Type::I64 {
                        return Err(mismatch(
                            Type::I64,
                            right.ty,
                            right.span,
                            "ordered comparison",
                        ));
                    }
                    Type::Bool
                }
                BinaryOp::Equal | BinaryOp::NotEqual => {
                    if left.ty != right.ty {
                        return Err(semantic_error(
                            "DM3009",
                            format!(
                                "equality operands must have the same type, found {:?} and {:?}",
                                left.ty, right.ty
                            ),
                            *operator_span,
                        ));
                    }
                    Type::Bool
                }
            };
            (
                TypedExprKind::Binary {
                    op: *op,
                    left: Box::new(left),
                    right: Box::new(right),
                    operator_span: *operator_span,
                },
                result_type,
            )
        }
        ExprKind::If {
            condition,
            then_value,
            else_value,
        } => {
            let condition = resolve_typed_expression(condition, names, function_names, signatures)?;
            if condition.ty != Type::Bool {
                return Err(mismatch(
                    Type::Bool,
                    condition.ty,
                    condition.span,
                    "if condition",
                ));
            }
            let then_value =
                resolve_typed_expression(then_value, names, function_names, signatures)?;
            let else_value =
                resolve_typed_expression(else_value, names, function_names, signatures)?;
            if then_value.ty != else_value.ty {
                return Err(semantic_error(
                    "DM3009",
                    format!(
                        "if branches must have the same type, found {:?} and {:?}",
                        then_value.ty, else_value.ty
                    ),
                    expression.span,
                ));
            }
            let result_type = then_value.ty;
            (
                TypedExprKind::If {
                    condition: Box::new(condition),
                    then_value: Box::new(then_value),
                    else_value: Box::new(else_value),
                },
                result_type,
            )
        }
    };
    Ok(TypedExpr {
        kind,
        ty,
        span: expression.span,
    })
}

fn type_check(program: &Program) -> Result<TypedProgram, Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();
    let mut function_names = std::collections::HashMap::new();
    let mut duplicate_functions = std::collections::HashSet::new();
    let mut signatures = Vec::with_capacity(program.functions.len());

    for (index, function) in program.functions.iter().enumerate() {
        if function_names.contains_key(&function.name) {
            duplicate_functions.insert(index);
            push_v02_diagnostic(
                &mut diagnostics,
                semantic_error(
                    "DM3005",
                    format!("duplicate function name '{}'", function.name),
                    function.name_span,
                ),
            );
        } else {
            function_names.insert(function.name.clone(), index);
        }
        signatures.push(FunctionSignature {
            parameter_types: function.parameters.iter().map(|p| p.ty).collect(),
            return_type: function.return_type,
        });
    }

    let entry_function = function_names.get("main").copied();
    match entry_function {
        None => {
            let end = program.functions.last().map_or(0, |f| f.span.end);
            push_v02_diagnostic(
                &mut diagnostics,
                semantic_error(
                    "DM3001",
                    "program must define exactly one 'fn main() -> i64' entry function",
                    Span { start: end, end },
                ),
            );
        }
        Some(index) => {
            let main = &program.functions[index];
            if !main.parameters.is_empty() || main.return_type != Type::I64 {
                push_v02_diagnostic(
                    &mut diagnostics,
                    semantic_error(
                        "DM3001",
                        "entry function must have the exact signature 'fn main() -> i64'",
                        main.name_span,
                    ),
                );
            }
        }
    }

    let mut typed_functions = Vec::with_capacity(program.functions.len());
    for (function_index, function) in program.functions.iter().enumerate() {
        if duplicate_functions.contains(&function_index) {
            continue;
        }
        if diagnostics.len() > MAX_DIAGNOSTICS {
            break;
        }

        let result = (|| -> Result<TypedFunction, Diagnostic> {
            let mut names = std::collections::HashMap::new();
            let mut parameter_names = std::collections::HashSet::new();
            let mut parameters = Vec::with_capacity(function.parameters.len());
            let mut local_types =
                Vec::with_capacity(function.parameters.len() + function.body.bindings.len());

            for (slot, parameter) in function.parameters.iter().enumerate() {
                if !parameter_names.insert(parameter.name.clone()) {
                    return Err(semantic_error(
                        "DM3006",
                        format!("duplicate parameter name '{}'", parameter.name),
                        parameter.name_span,
                    ));
                }
                names.insert(parameter.name.clone(), (slot, parameter.ty));
                local_types.push(parameter.ty);
                parameters.push(TypedParameter {
                    name: parameter.name.clone(),
                    slot,
                    ty: parameter.ty,
                    span: parameter.name_span,
                });
            }

            let mut bindings = Vec::with_capacity(function.body.bindings.len());
            for binding in &function.body.bindings {
                let value =
                    resolve_typed_expression(&binding.value, &names, &function_names, &signatures)?;
                if names.contains_key(&binding.name) {
                    let code = if parameter_names.contains(&binding.name) {
                        "DM3006"
                    } else {
                        "DM3002"
                    };
                    return Err(semantic_error(
                        code,
                        format!("duplicate local binding '{}'", binding.name),
                        binding.name_span,
                    ));
                }
                let slot = local_types.len();
                local_types.push(value.ty);
                names.insert(binding.name.clone(), (slot, value.ty));
                bindings.push(TypedBinding {
                    name: binding.name.clone(),
                    slot,
                    ty: value.ty,
                    value,
                    span: binding.span,
                });
            }

            let return_value = resolve_typed_expression(
                &function.body.return_value,
                &names,
                &function_names,
                &signatures,
            )?;
            if return_value.ty != function.return_type {
                return Err(mismatch(
                    function.return_type,
                    return_value.ty,
                    return_value.span,
                    "function return",
                ));
            }

            Ok(TypedFunction {
                name: function.name.clone(),
                parameters,
                return_type: function.return_type,
                bindings,
                local_types,
                return_value,
                span: function.span,
            })
        })();

        match result {
            Ok(function) => typed_functions.push(function),
            Err(error) => push_v02_diagnostic(&mut diagnostics, error),
        }
    }

    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }

    let entry_function = entry_function.expect("missing main is reported above");
    let typed = TypedProgram {
        functions: typed_functions,
        entry_function,
    };
    verify_typed(&typed).map_err(|message| {
        vec![semantic_error(
            "DM5001",
            format!("internal v0.2 typed IR verification failed: {message}"),
            program.functions[entry_function].span,
        )]
    })?;
    Ok(typed)
}

/// Compile a v0.2 source file through parsing, name resolution, and type checking.
/// The returned program has passed the independent typed-IR verifier.
pub fn compile(source: &str) -> Result<TypedProgram, Vec<Diagnostic>> {
    let syntax = parse(source)?;
    type_check(&syntax)
}

pub fn verify_typed(program: &TypedProgram) -> Result<(), String> {
    fn verify_expression(
        expression: &TypedExpr,
        function: &TypedFunction,
        program: &TypedProgram,
        available: usize,
        depth: usize,
        expression_nodes: &mut usize,
    ) -> Result<Type, String> {
        if depth > MAX_NESTING {
            return Err(format!(
                "IR expression depth exceeds the limit ({MAX_NESTING})"
            ));
        }
        *expression_nodes += 1;
        if *expression_nodes > MAX_EXPRESSION_NODES {
            return Err(format!(
                "IR expression node count exceeds the limit ({MAX_EXPRESSION_NODES})"
            ));
        }
        let inferred = match &expression.kind {
            TypedExprKind::I64(_) => Type::I64,
            TypedExprKind::Bool(_) => Type::Bool,
            TypedExprKind::Local(slot) => {
                if *slot >= available {
                    return Err(format!("IR references unavailable local slot {slot}"));
                }
                let ty = function
                    .local_types
                    .get(*slot)
                    .copied()
                    .ok_or_else(|| format!("IR local slot {slot} has no declared type"))?;
                if ty != expression.ty {
                    return Err(format!(
                        "IR local slot {slot} has an incorrect expression type"
                    ));
                }
                ty
            }
            TypedExprKind::Call {
                function_index,
                arguments,
            } => {
                let target = program.functions.get(*function_index).ok_or_else(|| {
                    format!("IR call references unknown function index {function_index}")
                })?;
                if arguments.len() != target.parameters.len() {
                    return Err(format!(
                        "IR call to '{}' has incorrect argument count",
                        target.name
                    ));
                }
                for (argument, parameter) in arguments.iter().zip(&target.parameters) {
                    let actual = verify_expression(
                        argument,
                        function,
                        program,
                        available,
                        depth + 1,
                        expression_nodes,
                    )?;
                    if actual != parameter.ty {
                        return Err(format!(
                            "IR call argument type mismatch for function '{}'",
                            target.name
                        ));
                    }
                }
                target.return_type
            }
            TypedExprKind::Negate { value, .. } => {
                let ty = verify_expression(
                    value,
                    function,
                    program,
                    available,
                    depth + 1,
                    expression_nodes,
                )?;
                if ty != Type::I64 {
                    return Err("IR unary negation operand is not i64".to_owned());
                }
                Type::I64
            }
            TypedExprKind::Binary {
                op, left, right, ..
            } => {
                let left_type = verify_expression(
                    left,
                    function,
                    program,
                    available,
                    depth + 1,
                    expression_nodes,
                )?;
                let right_type = verify_expression(
                    right,
                    function,
                    program,
                    available,
                    depth + 1,
                    expression_nodes,
                )?;
                match op {
                    BinaryOp::Add
                    | BinaryOp::Subtract
                    | BinaryOp::Multiply
                    | BinaryOp::Divide
                    | BinaryOp::Remainder => {
                        if left_type != Type::I64 || right_type != Type::I64 {
                            return Err("IR arithmetic operands must both be i64".to_owned());
                        }
                        Type::I64
                    }
                    BinaryOp::Less
                    | BinaryOp::LessEqual
                    | BinaryOp::Greater
                    | BinaryOp::GreaterEqual => {
                        if left_type != Type::I64 || right_type != Type::I64 {
                            return Err(
                                "IR ordered comparison operands must both be i64".to_owned()
                            );
                        }
                        Type::Bool
                    }
                    BinaryOp::Equal | BinaryOp::NotEqual => {
                        if left_type != right_type {
                            return Err("IR equality operands must have identical types".to_owned());
                        }
                        Type::Bool
                    }
                }
            }
            TypedExprKind::If {
                condition,
                then_value,
                else_value,
            } => {
                if verify_expression(
                    condition,
                    function,
                    program,
                    available,
                    depth + 1,
                    expression_nodes,
                )? != Type::Bool
                {
                    return Err("IR conditional condition is not bool".to_owned());
                }
                let then_type = verify_expression(
                    then_value,
                    function,
                    program,
                    available,
                    depth + 1,
                    expression_nodes,
                )?;
                let else_type = verify_expression(
                    else_value,
                    function,
                    program,
                    available,
                    depth + 1,
                    expression_nodes,
                )?;
                if then_type != else_type {
                    return Err("IR conditional branches have different types".to_owned());
                }
                then_type
            }
        };
        if inferred != expression.ty {
            return Err(format!(
                "IR expression type tag mismatch: inferred {inferred:?}, tagged {:?}",
                expression.ty
            ));
        }
        Ok(inferred)
    }

    if program.functions.is_empty() || program.entry_function >= program.functions.len() {
        return Err("IR entry function index is invalid".to_owned());
    }
    if program.functions.len() > MAX_FUNCTIONS {
        return Err(format!(
            "IR function count exceeds the limit ({MAX_FUNCTIONS})"
        ));
    }

    let mut expression_nodes = 0usize;
    let mut function_names = std::collections::HashSet::new();
    for function in &program.functions {
        if !function_names.insert(function.name.as_str()) {
            return Err(format!(
                "IR contains duplicate function '{}'",
                function.name
            ));
        }
    }

    let entry = &program.functions[program.entry_function];
    if entry.name != "main" || !entry.parameters.is_empty() || entry.return_type != Type::I64 {
        return Err(
            "IR entry function does not have the required main() -> i64 signature".to_owned(),
        );
    }

    for function in &program.functions {
        if function.parameters.len() > MAX_PARAMETERS {
            return Err(format!(
                "IR parameter count exceeds the limit ({MAX_PARAMETERS}) for '{}'",
                function.name
            ));
        }
        if function.local_types.len() > MAX_LOCALS {
            return Err(format!(
                "IR local count exceeds the limit ({MAX_LOCALS}) for '{}'",
                function.name
            ));
        }
        if function.local_types.len() != function.parameters.len() + function.bindings.len() {
            return Err(format!(
                "IR local type table size is invalid for '{}'",
                function.name
            ));
        }
        let mut names = std::collections::HashSet::new();
        for (slot, parameter) in function.parameters.iter().enumerate() {
            if parameter.slot != slot || function.local_types.get(slot) != Some(&parameter.ty) {
                return Err(format!(
                    "IR parameter slot invariant failed for '{}'",
                    function.name
                ));
            }
            if !names.insert(parameter.name.as_str()) {
                return Err(format!(
                    "IR contains duplicate parameter/local name in '{}'",
                    function.name
                ));
            }
        }
        for (index, binding) in function.bindings.iter().enumerate() {
            let expected_slot = function.parameters.len() + index;
            if binding.slot != expected_slot
                || function.local_types.get(expected_slot) != Some(&binding.ty)
            {
                return Err(format!(
                    "IR local slot invariant failed for '{}'",
                    function.name
                ));
            }
            if !names.insert(binding.name.as_str()) {
                return Err(format!(
                    "IR contains duplicate parameter/local name in '{}'",
                    function.name
                ));
            }
            let inferred = verify_expression(
                &binding.value,
                function,
                program,
                expected_slot,
                1,
                &mut expression_nodes,
            )?;
            if inferred != binding.ty {
                return Err(format!(
                    "IR local initializer type mismatch for '{}'",
                    binding.name
                ));
            }
        }
        let inferred = verify_expression(
            &function.return_value,
            function,
            program,
            function.local_types.len(),
            1,
            &mut expression_nodes,
        )?;
        if inferred != function.return_type {
            return Err(format!("IR return type mismatch for '{}'", function.name));
        }
    }
    Ok(())
}

#[cfg(test)]
mod semantic_tests {
    use super::*;

    fn run_compile(source: &str) -> Result<TypedProgram, String> {
        compile(source).map_err(|errors| errors[0].code.to_owned())
    }

    fn run_program(source: &str) -> Result<i64, String> {
        let program = run_compile(source)?;
        interpret(&program).map_err(|error| error.code.to_owned())
    }

    #[test]
    fn accumulates_semantic_errors_across_independent_functions() {
        let source = concat!(
            "fn helper() -> i64 { return missing_helper; } ",
            "fn main() -> i64 { return missing_main; }"
        );
        let errors = compile(source).expect_err("both functions contain unresolved names");
        assert_eq!(errors.len(), 2);
        assert!(errors.iter().all(|error| error.code == "DM3003"));
        assert!(errors[0].span.unwrap().start < errors[1].span.unwrap().start);
    }

    #[test]
    fn semantic_diagnostics_obey_the_global_limit_and_suppression_notice() {
        let mut source = String::new();
        for index in 0..(MAX_DIAGNOSTICS + 10) {
            source.push_str(&format!(
                "fn helper_{index}() -> i64 {{ return missing_{index}; }} "
            ));
        }
        source.push_str("fn main() -> i64 { return missing_main; }");

        let errors = compile(&source).expect_err("unresolved names must be reported");
        assert_eq!(errors.len(), MAX_DIAGNOSTICS + 1);
        assert_eq!(errors[MAX_DIAGNOSTICS].code, "DM9001");
        assert_eq!(
            errors.iter().filter(|error| error.code == "DM9001").count(),
            1
        );
        let suppression_span = errors[MAX_DIAGNOSTICS].span.unwrap();
        assert_eq!(
            &source[suppression_span.start..suppression_span.end],
            "missing_64"
        );
    }

    #[test]
    fn checks_all_functions_and_function_local_scopes() {
        let source = concat!(
            "fn main() -> i64 { let value = 2; return value; } ",
            "fn helper() -> i64 { let value = 1; return value; }"
        );
        assert_eq!(run_program(source), Ok(2));

        let parameter_initializer = "fn helper(seed: i64) -> i64 { let copy = seed; return copy; } fn main() -> i64 { return helper(42); }";
        assert_eq!(run_program(parameter_initializer), Ok(42));

        let unreachable_error =
            compile("fn main() -> i64 { return 0; } fn unused() -> i64 { return missing; }")
                .expect_err("unreachable functions must still be type-checked");
        assert_eq!(unreachable_error[0].code, "DM3003");
        let unreachable_span = unreachable_error[0].span.unwrap();
        assert_eq!(
            &"fn main() -> i64 { return 0; } fn unused() -> i64 { return missing; }"
                [unreachable_span.start..unreachable_span.end],
            "missing"
        );

        let self_reference = "fn main() -> i64 { let value = value; return 0; }";
        let self_reference_error =
            compile(self_reference).expect_err("a local is not visible in its own initializer");
        assert_eq!(self_reference_error[0].code, "DM3003");
        let self_reference_span = self_reference_error[0].span.unwrap();
        assert_eq!(
            &self_reference[self_reference_span.start..self_reference_span.end],
            "value"
        );
    }

    #[test]
    fn type_checks_forward_calls_and_multiple_functions() {
        let program = run_compile(
            "fn main() -> i64 { return sum(20, 22); } fn sum(a: i64, b: i64) -> i64 { return a + b; }",
        )
        .unwrap();
        assert_eq!(program.functions.len(), 2);
        assert_eq!(program.entry_function, 0);
        assert_eq!(program.functions[1].parameters[1].slot, 1);
    }

    #[test]
    fn type_checks_boolean_parameters_and_returns() {
        let program = run_compile(
            "fn identity(value: bool) -> bool { return value; } fn main() -> i64 { return if identity(true) { 1 } else { 0 }; }",
        )
        .unwrap();
        assert_eq!(program.functions[0].return_type, Type::Bool);
    }

    #[test]
    fn type_checks_recursive_and_mutually_recursive_call_targets() {
        let source = "fn even(n: i64) -> bool { return if n == 0 { true } else { odd(n - 1) }; } fn odd(n: i64) -> bool { return if n == 0 { false } else { even(n - 1) }; } fn main() -> i64 { return if even(8) { 1 } else { 0 }; }";
        let program = run_compile(source).unwrap();
        assert!(matches!(
            program.functions[0].return_value.kind,
            TypedExprKind::If { .. }
        ));
    }

    #[test]
    fn reports_missing_or_invalid_main() {
        assert_eq!(
            run_compile("fn helper() -> i64 { return 1; }").unwrap_err(),
            "DM3001"
        );
        assert_eq!(
            run_compile("fn main(value: i64) -> i64 { return value; }").unwrap_err(),
            "DM3001"
        );
        assert_eq!(
            run_compile("fn main() -> bool { return true; }").unwrap_err(),
            "DM3001"
        );
    }

    #[test]
    fn reports_duplicate_function_and_parameter_names() {
        assert_eq!(
            run_compile("fn main() -> i64 { return 0; } fn main() -> i64 { return 1; }")
                .unwrap_err(),
            "DM3005"
        );
        assert_eq!(
            run_compile(
                "fn helper(a: i64, a: i64) -> i64 { return a; } fn main() -> i64 { return 0; }"
            )
            .unwrap_err(),
            "DM3006"
        );
    }

    #[test]
    fn reports_duplicate_locals_and_parameter_local_collisions() {
        assert_eq!(
            run_compile("fn main() -> i64 { let x = 1; let x = 2; return x; }").unwrap_err(),
            "DM3002"
        );
        assert_eq!(
            run_compile(
                "fn helper(x: i64) -> i64 { let x = 2; return x; } fn main() -> i64 { return 0; }"
            )
            .unwrap_err(),
            "DM3006"
        );
    }

    #[test]
    fn reports_unknown_function_and_wrong_arity() {
        assert_eq!(
            run_compile("fn main() -> i64 { return missing(); }").unwrap_err(),
            "DM3007"
        );
        assert_eq!(
            run_compile("fn main() -> i64 { return add(1); } fn add(a: i64, b: i64) -> i64 { return a + b; }")
                .unwrap_err(),
            "DM3008"
        );
    }

    #[test]
    fn reports_each_function_argument_type_mismatch_at_the_argument_span() {
        let cases = [
            (
                "fn take(a: i64, b: bool) -> i64 { return a; } fn main() -> i64 { return take(true, false); }",
                "true",
            ),
            (
                "fn take(a: i64, b: bool) -> i64 { return a; } fn main() -> i64 { return take(1, 2); }",
                "2",
            ),
        ];
        for (source, expected_span) in cases {
            let errors = compile(source).unwrap_err();
            assert_eq!(errors[0].code, "DM3009");
            let span = errors[0]
                .span
                .expect("argument mismatch must have a source span");
            assert_eq!(&source[span.start..span.end], expected_span);
        }
    }

    #[test]
    fn reports_unknown_local_and_type_mismatches() {
        assert_eq!(
            run_compile("fn main() -> i64 { return absent; }").unwrap_err(),
            "DM3003"
        );
        assert_eq!(
            run_compile("fn main() -> i64 { return true; }").unwrap_err(),
            "DM3009"
        );
        assert_eq!(
            run_compile("fn main() -> i64 { return if 1 { 1 } else { 0 }; }").unwrap_err(),
            "DM3009"
        );
        assert_eq!(
            run_compile("fn main() -> i64 { return if true { 1 } else { false }; }").unwrap_err(),
            "DM3009"
        );
    }

    #[test]
    fn reports_semantic_diagnostic_primary_spans_for_each_category() {
        let cases = [
            ("fn helper() -> i64 { return 0; }", "DM3001", ""),
            (
                "fn main(value: i64) -> i64 { return value; }",
                "DM3001",
                "main",
            ),
            (
                "fn main() -> i64 { let value = 1; let value = 2; return 0; }",
                "DM3002",
                "value",
            ),
            ("fn main() -> i64 { return missing; }", "DM3003", "missing"),
            (
                "fn main() -> i64 { return 0; } fn main() -> i64 { return 1; }",
                "DM3005",
                "main",
            ),
            (
                "fn helper(dup: i64, dup: i64) -> i64 { return 0; } fn main() -> i64 { return 0; }",
                "DM3006",
                "dup",
            ),
            (
                "fn main() -> i64 { return missing(); }",
                "DM3007",
                "missing",
            ),
            (
                "fn helper(a: i64, b: i64) -> i64 { return a; } fn main() -> i64 { return helper(1); }",
                "DM3008",
                "helper",
            ),
            ("fn main() -> i64 { return true + 1; }", "DM3009", "true"),
        ];

        for (source, expected_code, expected_token) in cases {
            let errors = compile(source).expect_err("source must produce a semantic diagnostic");
            assert_eq!(errors[0].code, expected_code, "wrong code for {source}");
            let span = errors[0]
                .span
                .expect("semantic diagnostic must have a primary span");
            let expected_start = source.rfind(expected_token).unwrap();
            assert_eq!(span.start, expected_start, "wrong start for {source}");
            assert_eq!(
                &source[span.start..span.end],
                expected_token,
                "wrong primary token for {source}"
            );
        }
    }

    #[test]
    fn checks_operator_operand_types() {
        assert_eq!(
            run_compile("fn main() -> i64 { return true + 1; }").unwrap_err(),
            "DM3009"
        );
        assert_eq!(
            run_compile("fn main() -> i64 { return if true < 1 { 1 } else { 0 }; }").unwrap_err(),
            "DM3009"
        );
        assert_eq!(
            run_compile("fn main() -> i64 { return if true == 1 { 1 } else { 0 }; }").unwrap_err(),
            "DM3009"
        );
    }

    #[test]
    fn verifies_typed_program_and_rejects_tampered_type_tags() {
        let mut program = run_compile("fn main() -> i64 { return 42; }").unwrap();
        assert!(verify_typed(&program).is_ok());
        program.functions[0].return_value.ty = Type::Bool;
        assert!(verify_typed(&program).is_err());
    }

    #[test]
    fn verifier_rejects_ir_expression_depth_and_structural_limit_violations() {
        let mut program = run_compile("fn main() -> i64 { return 42; }").unwrap();
        let span = program.functions[0].return_value.span;
        let mut expression = TypedExpr {
            kind: TypedExprKind::I64(0),
            ty: Type::I64,
            span,
        };
        for _ in 0..MAX_NESTING {
            expression = TypedExpr {
                kind: TypedExprKind::Negate {
                    value: Box::new(expression),
                    operator_span: span,
                },
                ty: Type::I64,
                span,
            };
        }
        program.functions[0].return_value = expression;
        assert!(verify_typed(&program).unwrap_err().contains("depth"));

        let mut too_many_functions = run_compile("fn main() -> i64 { return 42; }").unwrap();
        too_many_functions.functions = (0..=MAX_FUNCTIONS)
            .map(|index| TypedFunction {
                name: if index == 0 {
                    "main".to_owned()
                } else {
                    format!("f{index}")
                },
                parameters: Vec::new(),
                return_type: Type::I64,
                bindings: Vec::new(),
                local_types: Vec::new(),
                return_value: TypedExpr {
                    kind: TypedExprKind::I64(0),
                    ty: Type::I64,
                    span,
                },
                span,
            })
            .collect();
        too_many_functions.entry_function = 0;
        assert!(
            verify_typed(&too_many_functions)
                .unwrap_err()
                .contains("function count")
        );
    }

    #[test]
    fn verifier_rejects_total_expression_node_limit_independently_of_parser() {
        fn balanced_expression(depth: usize, span: Span) -> TypedExpr {
            if depth == 0 {
                return TypedExpr {
                    kind: TypedExprKind::I64(1),
                    ty: Type::I64,
                    span,
                };
            }
            TypedExpr {
                kind: TypedExprKind::Binary {
                    op: BinaryOp::Add,
                    left: Box::new(balanced_expression(depth - 1, span)),
                    right: Box::new(balanced_expression(depth - 1, span)),
                    operator_span: span,
                },
                ty: Type::I64,
                span,
            }
        }

        let mut program = run_compile("fn main() -> i64 { return 42; }").unwrap();
        let span = program.functions[0].return_value.span;
        program.functions[0].return_value = balanced_expression(14, span);
        assert!(
            verify_typed(&program)
                .unwrap_err()
                .contains("expression node count")
        );
    }

    #[test]
    fn verifier_counts_expression_nodes_across_the_compilation_unit() {
        fn balanced_expression(depth: u32, span: Span) -> TypedExpr {
            if depth == 0 {
                return TypedExpr {
                    kind: TypedExprKind::I64(1),
                    ty: Type::I64,
                    span,
                };
            }
            TypedExpr {
                kind: TypedExprKind::Binary {
                    op: BinaryOp::Add,
                    left: Box::new(balanced_expression(depth - 1, span)),
                    right: Box::new(balanced_expression(depth - 1, span)),
                    operator_span: span,
                },
                ty: Type::I64,
                span,
            }
        }

        let source = "fn main() -> i64 { return 0; } fn helper() -> i64 { return 0; }";
        let mut program = run_compile(source).unwrap();
        let span = program.functions[0].return_value.span;
        let expression = balanced_expression(13, span);

        let mut individually_valid = program.clone();
        individually_valid.functions[0].return_value = expression.clone();
        assert!(verify_typed(&individually_valid).is_ok());

        program.functions[0].return_value = expression.clone();
        program.functions[1].return_value = expression;
        assert!(
            verify_typed(&program)
                .unwrap_err()
                .contains("expression node count exceeds the limit")
        );
    }

    #[test]
    fn verifier_rejects_parameter_and_local_resource_limit_violations() {
        let mut too_many_parameters = run_compile("fn main() -> i64 { return 42; }").unwrap();
        let span = too_many_parameters.functions[0].span;
        let mut helper = too_many_parameters.functions[0].clone();
        helper.name = "helper".to_owned();
        helper.parameters = (0..=MAX_PARAMETERS)
            .map(|slot| TypedParameter {
                name: format!("p{slot}"),
                slot,
                ty: Type::I64,
                span,
            })
            .collect();
        helper.local_types = vec![Type::I64; MAX_PARAMETERS + 1];
        too_many_parameters.functions.push(helper);
        assert!(
            verify_typed(&too_many_parameters)
                .unwrap_err()
                .contains("parameter count")
        );

        let mut too_many_locals = run_compile("fn main() -> i64 { return 42; }").unwrap();
        let mut helper = too_many_locals.functions[0].clone();
        helper.name = "helper".to_owned();
        helper.local_types = vec![Type::I64; MAX_LOCALS + 1];
        too_many_locals.functions.push(helper);
        assert!(
            verify_typed(&too_many_locals)
                .unwrap_err()
                .contains("local count")
        );
    }

    #[test]
    fn verifier_counts_parameters_toward_the_per_function_local_limit() {
        let mut program = run_compile("fn main() -> i64 { return 0; }").unwrap();
        let span = program.functions[0].span;
        let mut helper = program.functions[0].clone();
        helper.name = "helper".to_owned();
        helper.parameters = (0..MAX_PARAMETERS)
            .map(|slot| TypedParameter {
                name: format!("p{slot}"),
                slot,
                ty: Type::I64,
                span,
            })
            .collect();
        helper.local_types = vec![Type::I64; MAX_LOCALS + 1];
        program.functions.push(helper);

        assert!(verify_typed(&program).unwrap_err().contains("local count"));
    }

    #[test]
    fn verifier_rejects_malformed_call_targets_and_argument_types() {
        let source = "fn main() -> i64 { return identity(1); } fn identity(value: i64) -> i64 { return value; }";
        let mut unknown_target = run_compile(source).unwrap();
        if let TypedExprKind::Call { function_index, .. } =
            &mut unknown_target.functions[0].return_value.kind
        {
            *function_index = usize::MAX;
        } else {
            panic!("expected the entry return expression to be a call");
        }
        assert!(
            verify_typed(&unknown_target)
                .unwrap_err()
                .contains("unknown function index")
        );

        let mut wrong_argument_type = run_compile(source).unwrap();
        if let TypedExprKind::Call { arguments, .. } =
            &mut wrong_argument_type.functions[0].return_value.kind
        {
            arguments[0].kind = TypedExprKind::Bool(true);
            arguments[0].ty = Type::Bool;
        } else {
            panic!("expected the entry return expression to be a call");
        }
        assert!(
            verify_typed(&wrong_argument_type)
                .unwrap_err()
                .contains("argument type mismatch")
        );
    }

    #[test]
    fn verifier_rejects_malformed_function_signatures_and_conditional_branches() {
        let mut wrong_signature = run_compile(
            "fn main() -> i64 { return identity(1); } fn identity(value: i64) -> i64 { return value; }",
        )
        .unwrap();
        wrong_signature.functions[1].return_type = Type::Bool;
        assert!(
            verify_typed(&wrong_signature)
                .unwrap_err()
                .contains("type tag mismatch")
        );

        let mut non_boolean_condition =
            run_compile("fn main() -> i64 { return if true { 1 } else { 0 }; }").unwrap();
        if let TypedExprKind::If { condition, .. } =
            &mut non_boolean_condition.functions[0].return_value.kind
        {
            condition.kind = TypedExprKind::I64(1);
            condition.ty = Type::I64;
        } else {
            panic!("expected a conditional return expression");
        }
        assert!(
            verify_typed(&non_boolean_condition)
                .unwrap_err()
                .contains("condition is not bool")
        );

        let mut mismatched_branches =
            run_compile("fn main() -> i64 { return if true { 1 } else { 0 }; }").unwrap();
        if let TypedExprKind::If { else_value, .. } =
            &mut mismatched_branches.functions[0].return_value.kind
        {
            else_value.kind = TypedExprKind::Bool(false);
            else_value.ty = Type::Bool;
        } else {
            panic!("expected a conditional return expression");
        }
        assert!(
            verify_typed(&mismatched_branches)
                .unwrap_err()
                .contains("branches have different types")
        );
    }

    #[test]
    fn verifier_rejects_invalid_entry_points_and_duplicate_function_names() {
        let mut invalid_entry_index = run_compile("fn main() -> i64 { return 0; }").unwrap();
        invalid_entry_index.entry_function = usize::MAX;
        assert!(
            verify_typed(&invalid_entry_index)
                .unwrap_err()
                .contains("entry function index is invalid")
        );

        let mut invalid_entry_signature = run_compile("fn main() -> i64 { return 0; }").unwrap();
        invalid_entry_signature.functions[0].return_type = Type::Bool;
        assert!(
            verify_typed(&invalid_entry_signature)
                .unwrap_err()
                .contains("entry function does not have the required")
        );

        let mut duplicate_names =
            run_compile("fn main() -> i64 { return 0; } fn helper() -> i64 { return 1; }").unwrap();
        duplicate_names.functions[1].name = "main".to_owned();
        assert!(
            verify_typed(&duplicate_names)
                .unwrap_err()
                .contains("duplicate function")
        );
    }

    #[test]
    fn verifier_rejects_malformed_call_arity() {
        let source = "fn main() -> i64 { return identity(1); } fn identity(value: i64) -> i64 { return value; }";
        let mut program = run_compile(source).unwrap();
        if let TypedExprKind::Call { arguments, .. } = &mut program.functions[0].return_value.kind {
            arguments.clear();
        } else {
            panic!("expected the entry return expression to be a call");
        }
        assert!(
            verify_typed(&program)
                .unwrap_err()
                .contains("incorrect argument count")
        );
    }

    #[test]
    fn verifier_rejects_corrupted_parameter_and_local_slots() {
        let mut parameter_slot = run_compile(
            "fn identity(value: i64) -> i64 { return value; } fn main() -> i64 { return identity(1); }",
        )
        .unwrap();
        parameter_slot.functions[0].parameters[0].slot = 1;
        assert!(
            verify_typed(&parameter_slot)
                .unwrap_err()
                .contains("parameter slot invariant")
        );

        let mut local_slot =
            run_compile("fn main() -> i64 { let value = 1; return value; }").unwrap();
        local_slot.functions[0].bindings[0].slot = 2;
        assert!(
            verify_typed(&local_slot)
                .unwrap_err()
                .contains("local slot invariant")
        );
    }

    #[test]
    fn verifier_rejects_duplicate_parameter_and_local_names() {
        let mut program = run_compile(
            "fn helper(value: i64) -> i64 { let result = value; return result; } fn main() -> i64 { return helper(1); }",
        )
        .unwrap();
        program.functions[0].bindings[0].name = "value".to_owned();
        assert!(
            verify_typed(&program)
                .unwrap_err()
                .contains("duplicate parameter/local name")
        );
    }

    #[test]
    fn verifier_rejects_empty_program_and_malformed_local_type_tables() {
        let mut empty = run_compile("fn main() -> i64 { return 0; }").unwrap();
        empty.functions.clear();
        assert!(
            verify_typed(&empty)
                .unwrap_err()
                .contains("entry function index is invalid")
        );

        let mut malformed_table =
            run_compile("fn main() -> i64 { let value = 1; return value; }").unwrap();
        malformed_table.functions[0].local_types.clear();
        assert!(
            verify_typed(&malformed_table)
                .unwrap_err()
                .contains("local type table size is invalid")
        );
    }

    #[test]
    fn verifier_rejects_malformed_unary_and_arithmetic_operand_types() {
        let mut unary = run_compile("fn main() -> i64 { return -1; }").unwrap();
        if let TypedExprKind::Negate { value, .. } = &mut unary.functions[0].return_value.kind {
            value.kind = TypedExprKind::Bool(true);
            value.ty = Type::Bool;
        } else {
            panic!("expected a unary negation expression");
        }
        assert!(
            verify_typed(&unary)
                .unwrap_err()
                .contains("unary negation operand is not i64")
        );

        let mut arithmetic = run_compile("fn main() -> i64 { return 1 + 2; }").unwrap();
        if let TypedExprKind::Binary { left, .. } = &mut arithmetic.functions[0].return_value.kind {
            left.kind = TypedExprKind::Bool(true);
            left.ty = Type::Bool;
        } else {
            panic!("expected an arithmetic binary expression");
        }
        assert!(
            verify_typed(&arithmetic)
                .unwrap_err()
                .contains("arithmetic operands must both be i64")
        );
    }

    #[test]
    fn verifier_rejects_malformed_ordered_and_equality_operand_types() {
        let mut ordered =
            run_compile("fn main() -> i64 { return if 1 < 2 { 1 } else { 0 }; }").unwrap();
        if let TypedExprKind::If { condition, .. } = &mut ordered.functions[0].return_value.kind {
            if let TypedExprKind::Binary { left, .. } = &mut condition.kind {
                left.kind = TypedExprKind::Bool(true);
                left.ty = Type::Bool;
            } else {
                panic!("expected an ordered comparison condition");
            }
        } else {
            panic!("expected a conditional expression");
        }
        assert!(
            verify_typed(&ordered)
                .unwrap_err()
                .contains("ordered comparison operands must both be i64")
        );

        let mut equality =
            run_compile("fn main() -> i64 { return if 1 == 1 { 1 } else { 0 }; }").unwrap();
        if let TypedExprKind::If { condition, .. } = &mut equality.functions[0].return_value.kind {
            if let TypedExprKind::Binary { right, .. } = &mut condition.kind {
                right.kind = TypedExprKind::Bool(true);
                right.ty = Type::Bool;
            } else {
                panic!("expected an equality comparison condition");
            }
        } else {
            panic!("expected a conditional expression");
        }
        assert!(
            verify_typed(&equality)
                .unwrap_err()
                .contains("equality operands must have identical types")
        );
    }

    #[test]
    fn verifier_rejects_local_initializer_type_table_tampering() {
        let mut program = run_compile("fn main() -> i64 { let value = 1; return value; }").unwrap();
        program.functions[0].bindings[0].ty = Type::Bool;
        program.functions[0].local_types[0] = Type::Bool;
        assert!(
            verify_typed(&program)
                .unwrap_err()
                .contains("local initializer type mismatch")
        );
    }

    #[test]
    fn verifier_rejects_function_return_type_tampering() {
        let mut program =
            run_compile("fn main() -> i64 { return 0; } fn helper() -> i64 { return 1; }").unwrap();
        program.functions[1].return_type = Type::Bool;
        assert!(
            verify_typed(&program)
                .unwrap_err()
                .contains("return type mismatch for 'helper'")
        );
    }

    #[test]
    fn verifier_rejects_forward_local_slot_in_initializer() {
        let mut program = run_compile(
            "fn main() -> i64 { let first = 1; let second = first + 2; return second; }",
        )
        .unwrap();
        if let TypedExprKind::Binary { right, .. } =
            &mut program.functions[0].bindings[1].value.kind
        {
            right.kind = TypedExprKind::Local(2);
        }
        assert!(
            verify_typed(&program)
                .unwrap_err()
                .contains("unavailable local slot")
        );
    }

    #[test]
    fn reports_v02_host_type_sizes_for_resource_research() {
        eprintln!(
            "V02_TYPE_SIZES bytes: Token={} TokenKind={} Expr={} ExprKind={} TypedExpr={} TypedExprKind={} RuntimeValue={} Span={}",
            std::mem::size_of::<Token>(),
            std::mem::size_of::<TokenKind>(),
            std::mem::size_of::<Expr>(),
            std::mem::size_of::<ExprKind>(),
            std::mem::size_of::<TypedExpr>(),
            std::mem::size_of::<TypedExprKind>(),
            std::mem::size_of::<RuntimeValue>(),
            std::mem::size_of::<Span>(),
        );
    }

}

const MAX_CALL_DEPTH: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeValue {
    I64(i64),
    Bool(bool),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeError {
    pub code: &'static str,
    pub message: String,
    pub span: Span,
}

fn runtime_error(code: &'static str, message: impl Into<String>, span: Span) -> RuntimeError {
    RuntimeError {
        code,
        message: message.into(),
        span,
    }
}

fn evaluate_typed_expression(
    expression: &TypedExpr,
    locals: &[RuntimeValue],
    program: &TypedProgram,
    active_frames: usize,
) -> Result<RuntimeValue, RuntimeError> {
    enum Task<'a> {
        Evaluate(&'a TypedExpr),
        Negate(Span),
        Binary(BinaryOp, Span),
        SelectIf {
            then_value: &'a TypedExpr,
            else_value: &'a TypedExpr,
            expression_span: Span,
        },
        Call {
            function_index: usize,
            argument_count: usize,
            call_span: Span,
        },
    }

    // Expression traversal uses an explicit heap-backed stack. This keeps
    // expression depth independent from the bounded function-call stack.
    let mut tasks = vec![Task::Evaluate(expression)];
    let mut values = Vec::new();

    while let Some(task) = tasks.pop() {
        match task {
            Task::Evaluate(expression) => match &expression.kind {
                TypedExprKind::I64(value) => values.push(RuntimeValue::I64(*value)),
                TypedExprKind::Bool(value) => values.push(RuntimeValue::Bool(*value)),
                TypedExprKind::Local(slot) => {
                    let value = locals.get(*slot).copied().ok_or_else(|| {
                        runtime_error(
                            "DM5001",
                            format!("verified IR referenced missing local slot {slot}"),
                            expression.span,
                        )
                    })?;
                    values.push(value);
                }
                TypedExprKind::Call {
                    function_index,
                    arguments,
                } => {
                    tasks.push(Task::Call {
                        function_index: *function_index,
                        argument_count: arguments.len(),
                        call_span: expression.span,
                    });
                    for argument in arguments.iter().rev() {
                        tasks.push(Task::Evaluate(argument));
                    }
                }
                TypedExprKind::Negate {
                    value,
                    operator_span,
                } => {
                    tasks.push(Task::Negate(*operator_span));
                    tasks.push(Task::Evaluate(value));
                }
                TypedExprKind::Binary {
                    op,
                    left,
                    right,
                    operator_span,
                } => {
                    tasks.push(Task::Binary(*op, *operator_span));
                    tasks.push(Task::Evaluate(right));
                    tasks.push(Task::Evaluate(left));
                }
                TypedExprKind::If {
                    condition,
                    then_value,
                    else_value,
                } => {
                    tasks.push(Task::SelectIf {
                        then_value,
                        else_value,
                        expression_span: expression.span,
                    });
                    tasks.push(Task::Evaluate(condition));
                }
            },
            Task::Negate(operator_span) => {
                let value = values.pop().ok_or_else(|| {
                    runtime_error(
                        "DM5001",
                        "verified IR expression stack underflow during negation",
                        operator_span,
                    )
                })?;
                let RuntimeValue::I64(value) = value else {
                    return Err(runtime_error(
                        "DM5001",
                        "verified IR unary negation produced a non-i64 value",
                        operator_span,
                    ));
                };
                let result = value.checked_neg().map(RuntimeValue::I64).ok_or_else(|| {
                    runtime_error("DM4001", "integer negation overflow", operator_span)
                })?;
                values.push(result);
            }
            Task::Binary(op, operator_span) => {
                let right = values.pop().ok_or_else(|| {
                    runtime_error(
                        "DM5001",
                        "verified IR expression stack underflow at binary right operand",
                        operator_span,
                    )
                })?;
                let left = values.pop().ok_or_else(|| {
                    runtime_error(
                        "DM5001",
                        "verified IR expression stack underflow at binary left operand",
                        operator_span,
                    )
                })?;
                values.push(evaluate_binary(op, left, right, operator_span)?);
            }
            Task::SelectIf {
                then_value,
                else_value,
                expression_span,
            } => {
                let condition = values.pop().ok_or_else(|| {
                    runtime_error(
                        "DM5001",
                        "verified IR expression stack underflow at conditional",
                        expression_span,
                    )
                })?;
                let RuntimeValue::Bool(condition) = condition else {
                    return Err(runtime_error(
                        "DM5001",
                        "verified IR conditional condition produced a non-bool value",
                        expression_span,
                    ));
                };
                tasks.push(Task::Evaluate(if condition {
                    then_value
                } else {
                    else_value
                }));
            }
            Task::Call {
                function_index,
                argument_count,
                call_span,
            } => {
                if values.len() < argument_count {
                    return Err(runtime_error(
                        "DM5001",
                        "verified IR expression stack underflow at function call",
                        call_span,
                    ));
                }
                let arguments = values.split_off(values.len() - argument_count);
                let result =
                    execute_function(function_index, arguments, call_span, program, active_frames)?;
                values.push(result);
            }
        }
    }

    if values.len() != 1 {
        return Err(runtime_error(
            "DM5001",
            "verified IR expression left an invalid number of runtime values",
            expression.span,
        ));
    }
    values.pop().ok_or_else(|| {
        runtime_error(
            "DM5001",
            "verified IR expression produced no runtime value",
            expression.span,
        )
    })
}

fn evaluate_binary(
    op: BinaryOp,
    left: RuntimeValue,
    right: RuntimeValue,
    operator_span: Span,
) -> Result<RuntimeValue, RuntimeError> {
    let overflow = |message: &str| runtime_error("DM4001", message, operator_span);
    match (op, left, right) {
        (BinaryOp::Add, RuntimeValue::I64(a), RuntimeValue::I64(b)) => a
            .checked_add(b)
            .map(RuntimeValue::I64)
            .ok_or_else(|| overflow("integer addition overflow")),
        (BinaryOp::Subtract, RuntimeValue::I64(a), RuntimeValue::I64(b)) => a
            .checked_sub(b)
            .map(RuntimeValue::I64)
            .ok_or_else(|| overflow("integer subtraction overflow")),
        (BinaryOp::Multiply, RuntimeValue::I64(a), RuntimeValue::I64(b)) => a
            .checked_mul(b)
            .map(RuntimeValue::I64)
            .ok_or_else(|| overflow("integer multiplication overflow")),
        (BinaryOp::Divide, RuntimeValue::I64(_), RuntimeValue::I64(0)) => {
            Err(runtime_error("DM4002", "division by zero", operator_span))
        }
        (BinaryOp::Divide, RuntimeValue::I64(a), RuntimeValue::I64(b)) => a
            .checked_div(b)
            .map(RuntimeValue::I64)
            .ok_or_else(|| overflow("integer division overflow")),
        (BinaryOp::Remainder, RuntimeValue::I64(_), RuntimeValue::I64(0)) => {
            Err(runtime_error("DM4003", "remainder by zero", operator_span))
        }
        (BinaryOp::Remainder, RuntimeValue::I64(a), RuntimeValue::I64(b)) => a
            .checked_rem(b)
            .map(RuntimeValue::I64)
            .ok_or_else(|| overflow("integer remainder overflow")),
        (BinaryOp::Less, RuntimeValue::I64(a), RuntimeValue::I64(b)) => {
            Ok(RuntimeValue::Bool(a < b))
        }
        (BinaryOp::LessEqual, RuntimeValue::I64(a), RuntimeValue::I64(b)) => {
            Ok(RuntimeValue::Bool(a <= b))
        }
        (BinaryOp::Greater, RuntimeValue::I64(a), RuntimeValue::I64(b)) => {
            Ok(RuntimeValue::Bool(a > b))
        }
        (BinaryOp::GreaterEqual, RuntimeValue::I64(a), RuntimeValue::I64(b)) => {
            Ok(RuntimeValue::Bool(a >= b))
        }
        (BinaryOp::Equal, a, b) => Ok(RuntimeValue::Bool(a == b)),
        (BinaryOp::NotEqual, a, b) => Ok(RuntimeValue::Bool(a != b)),
        _ => Err(runtime_error(
            "DM5001",
            "verified IR contains an operator/value type mismatch",
            operator_span,
        )),
    }
}

fn execute_function(
    function_index: usize,
    arguments: Vec<RuntimeValue>,
    call_span: Span,
    program: &TypedProgram,
    active_frames: usize,
) -> Result<RuntimeValue, RuntimeError> {
    if active_frames >= MAX_CALL_DEPTH {
        return Err(runtime_error(
            "DM4004",
            format!("maximum active call depth ({MAX_CALL_DEPTH}) exceeded"),
            call_span,
        ));
    }

    let function = program.functions.get(function_index).ok_or_else(|| {
        runtime_error(
            "DM5001",
            format!("verified IR references unknown function index {function_index}"),
            call_span,
        )
    })?;
    if arguments.len() != function.parameters.len() {
        return Err(runtime_error(
            "DM5001",
            "verified IR call has an incorrect argument count",
            call_span,
        ));
    }

    let mut locals = arguments;
    for (argument, parameter) in locals.iter().zip(&function.parameters) {
        let matches_type = matches!(
            (*argument, parameter.ty),
            (RuntimeValue::I64(_), Type::I64) | (RuntimeValue::Bool(_), Type::Bool)
        );
        if !matches_type {
            return Err(runtime_error(
                "DM5001",
                "verified IR call argument has an incorrect runtime type",
                call_span,
            ));
        }
    }

    let frame_depth = active_frames + 1;
    for binding in &function.bindings {
        let value = evaluate_typed_expression(&binding.value, &locals, program, frame_depth)?;
        locals.push(value);
    }
    evaluate_typed_expression(&function.return_value, &locals, program, frame_depth)
}

/// Execute verified v0.2 IR with checked i64 arithmetic and bounded call depth.
///
/// Only the entry function's i64 result is exposed as the program result.
pub fn interpret(program: &TypedProgram) -> Result<i64, RuntimeError> {
    verify_typed(program).map_err(|message| {
        let span = program
            .functions
            .get(program.entry_function)
            .map_or(Span { start: 0, end: 0 }, |function| {
                function.return_value.span
            });
        runtime_error(
            "DM5001",
            format!("refusing to interpret unverified IR: {message}"),
            span,
        )
    })?;

    let entry = &program.functions[program.entry_function];
    match execute_function(program.entry_function, Vec::new(), entry.span, program, 0)? {
        RuntimeValue::I64(value) => Ok(value),
        RuntimeValue::Bool(_) => Err(runtime_error(
            "DM5001",
            "verified entry function returned a non-i64 value",
            entry.return_value.span,
        )),
    }
}

#[cfg(test)]
mod interpreter_tests {
    use super::*;

    fn run(source: &str) -> Result<i64, String> {
        let program = compile(source).map_err(|errors| errors[0].code.to_owned())?;
        interpret(&program).map_err(|error| error.code.to_owned())
    }

    #[test]
    fn interprets_multiple_functions_and_direct_calls() {
        assert_eq!(
            run(
                "fn main() -> i64 { return sum(20, 22); } fn sum(a: i64, b: i64) -> i64 { return a + b; }"
            ),
            Ok(42)
        );
    }

    #[test]
    fn interprets_boolean_values_comparisons_and_conditionals() {
        assert_eq!(
            run(
                "fn main() -> i64 { let positive = 5 > 0; return if positive == true { 42 } else { 0 }; }"
            ),
            Ok(42)
        );
        assert_eq!(
            run("fn main() -> i64 { return if 3 <= 2 { 0 } else { 42 }; }"),
            Ok(42)
        );
    }

    #[test]
    fn evaluates_every_ordered_comparison_and_boolean_inequality() {
        for (operator, expected) in [
            ("<", 42),
            ("<=", 42),
            (">", 0),
            (">=", 0),
            ("==", 0),
            ("!=", 42),
        ] {
            let source =
                format!("fn main() -> i64 {{ return if 1 {operator} 2 {{ 42 }} else {{ 0 }}; }}");
            assert_eq!(run(&source), Ok(expected), "operator {operator}");
        }

        assert_eq!(
            run("fn main() -> i64 { return if true != false { 42 } else { 0 }; }"),
            Ok(42)
        );
        assert_eq!(
            run("fn main() -> i64 { return if true == false { 42 } else { 0 }; }"),
            Ok(0)
        );
    }

    #[test]
    fn evaluates_only_the_selected_conditional_branch() {
        assert_eq!(
            run("fn main() -> i64 { return if true { 42 } else { 1 / 0 }; }"),
            Ok(42)
        );
        assert_eq!(
            run("fn main() -> i64 { return if false { 1 / 0 } else { 42 }; }"),
            Ok(42)
        );
    }

    #[test]
    fn evaluates_function_arguments_from_left_to_right() {
        let source = "fn main() -> i64 { return pair(9223372036854775807 + 1, 1 / 0); } fn pair(a: i64, b: i64) -> i64 { return a + b; }";
        let program = compile(source).unwrap();
        let error = interpret(&program).unwrap_err();
        assert_eq!(error.code, "DM4001");
        assert_eq!(&source[error.span.start..error.span.end], "+");
    }

    #[test]
    fn evaluates_binary_operands_from_left_to_right() {
        let source = "fn main() -> i64 { return (9223372036854775807 + 1) + (1 / 0); }";
        let program = compile(source).unwrap();
        let error = interpret(&program).unwrap_err();
        assert_eq!(error.code, "DM4001");
        assert_eq!(&source[error.span.start..error.span.end], "+");
    }

    #[test]
    fn preserves_left_associativity_and_mixed_comparison_precedence() {
        assert_eq!(run("fn main() -> i64 { return 20 - 5 - 3; }"), Ok(12));
        assert_eq!(
            run("fn main() -> i64 { return if true == 2 < 3 { 42 } else { 0 }; }"),
            Ok(42)
        );
        assert_eq!(
            run("fn main() -> i64 { return if (1 < 2) == (2 < 3) { 42 } else { 0 }; }"),
            Ok(42)
        );
    }

    #[test]
    fn executes_recursive_and_mutually_recursive_functions() {
        let source = "fn even(n: i64) -> bool { return if n == 0 { true } else { odd(n - 1) }; } fn odd(n: i64) -> bool { return if n == 0 { false } else { even(n - 1) }; } fn main() -> i64 { return if even(10) { 42 } else { 0 }; }";
        assert_eq!(run(source), Ok(42));
    }

    #[test]
    fn enforces_the_256_active_frame_limit_at_the_call_site() {
        let source = "fn recurse(n: i64) -> i64 { return recurse(n + 1); } fn main() -> i64 { return recurse(0); }";
        let program = compile(source).unwrap();
        let error = interpret(&program).unwrap_err();
        assert_eq!(error.code, "DM4004");
        assert_eq!(&source[error.span.start..error.span.end], "recurse(n + 1)");
    }

    #[test]
    fn deeply_nested_call_arguments_do_not_expand_the_host_expression_stack() {
        let wrapper_count = 64usize;
        let wrappers = (0..wrapper_count)
            .map(|index| format!("fn wrap{index}(value: i64) -> i64 {{ return value; }}"))
            .collect::<Vec<_>>()
            .join(" ");
        let nested_calls = (0..wrapper_count)
            .rev()
            .fold("recurse(n + 1)".to_owned(), |expression, index| {
                format!("wrap{index}({expression})")
            });
        let source = format!(
            "fn recurse(n: i64) -> i64 {{ return {nested_calls}; }} \
             fn main() -> i64 {{ return recurse(0); }} {wrappers}"
        );
        let program = compile(&source).unwrap();
        let error = interpret(&program).unwrap_err();
        assert_eq!(error.code, "DM4004");
    }

    #[test]
    fn runtime_arithmetic_diagnostics_point_to_the_failing_operator() {
        let cases = [
            (
                "fn main() -> i64 { return 9223372036854775807 + 1; }",
                "DM4001",
                "+",
            ),
            ("fn main() -> i64 { return 5 / 0; }", "DM4002", "/"),
            ("fn main() -> i64 { return 5 % 0; }", "DM4003", "%"),
        ];

        for (source, expected_code, expected_operator) in cases {
            let program = compile(source).unwrap();
            let error = interpret(&program).expect_err("runtime operation must fail");
            assert_eq!(error.code, expected_code);
            assert_eq!(&source[error.span.start..error.span.end], expected_operator);
        }
    }

    #[test]
    fn refusing_unverified_ir_reports_the_entry_expression_span() {
        let source = "fn main() -> i64 { return 42; }";
        let mut program = compile(source).unwrap();
        program.functions[0].return_value.ty = Type::Bool;

        let error = interpret(&program).expect_err("tampered typed IR must be rejected");
        assert_eq!(error.code, "DM5001");
        assert_eq!(&source[error.span.start..error.span.end], "42");
    }

    #[test]
    fn preserves_checked_arithmetic_runtime_errors() {
        assert_eq!(
            run("fn main() -> i64 { return 9223372036854775807 + 1; }"),
            Err("DM4001".to_owned())
        );
        assert_eq!(
            run("fn main() -> i64 { return 5 / 0; }"),
            Err("DM4002".to_owned())
        );
        assert_eq!(
            run("fn main() -> i64 { return 5 % 0; }"),
            Err("DM4003".to_owned())
        );
        assert_eq!(
            run("fn main() -> i64 { return -(-9223372036854775807 - 1); }"),
            Err("DM4001".to_owned())
        );
    }

    #[test]
    fn accepts_exactly_256_active_frames_and_rejects_the_next_call() {
        let source = "fn recurse(n: i64) -> i64 { return if n == 0 { 42 } else { recurse(n - 1) }; } fn main() -> i64 { return recurse(254); }";
        assert_eq!(run(source), Ok(42));

        let one_too_deep = source.replace("recurse(254)", "recurse(255)");
        let program = compile(&one_too_deep).unwrap();
        let error = interpret(&program).unwrap_err();
        assert_eq!(error.code, "DM4004");
    }

    #[test]
    fn preserves_all_inherited_checked_i64_arithmetic_edges() {
        for source in [
            "fn main() -> i64 { return (-9223372036854775807 - 1) / -1; }",
            "fn main() -> i64 { return (-9223372036854775807 - 1) % -1; }",
            "fn main() -> i64 { return (-9223372036854775807 - 1) - 1; }",
            "fn main() -> i64 { return 9223372036854775807 * 2; }",
        ] {
            assert_eq!(run(source), Err("DM4001".to_owned()), "{source}");
        }

        assert_eq!(run("fn main() -> i64 { return -7 / 3; }"), Ok(-2));
        assert_eq!(run("fn main() -> i64 { return -7 % 3; }"), Ok(-1));
        assert_eq!(run("fn main() -> i64 { return 7 / -3; }"), Ok(-2));
        assert_eq!(run("fn main() -> i64 { return 7 % -3; }"), Ok(1));
    }

    #[test]
    fn rejects_unverified_typed_ir_before_execution() {
        let mut program = compile("fn main() -> i64 { return 42; }").unwrap();
        program.functions[0].return_value.ty = Type::Bool;
        let error = interpret(&program).unwrap_err();
        assert_eq!(error.code, "DM5001");
        assert!(error.message.contains("unverified IR"));
    }
}
