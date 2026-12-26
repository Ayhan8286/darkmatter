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

    fn parse_program(&mut self) -> Result<Program, Diagnostic> {
        let mut functions = Vec::new();
        while matches!(self.current().kind, TokenKind::Fn) {
            if functions.len() >= MAX_FUNCTIONS {
                return Err(self.limit_error(format!(
                    "function declaration limit ({MAX_FUNCTIONS}) exceeded"
                )));
            }
            functions.push(self.parse_function()?);
        }
        if functions.is_empty() {
            return Err(self.error("a v0.2 source file must contain at least one function"));
        }
        self.expect(TokenKind::Eof, "end of file")?;
        Ok(Program { functions })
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
        let mut seen_non_associative = None;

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
            if non_associative && seen_non_associative == Some(left_bp) {
                return Err(self.error(
                    "comparison and equality operators cannot be chained without parentheses",
                ));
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
            if non_associative {
                seen_non_associative = Some(left_bp);
            }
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
    parser.parse_program().map_err(|error| vec![error])
}

#[cfg(test)]
mod tests {
    use super::*;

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
        for expression in ["1 < 2 < 3", "1 == 2 == 3"] {
            let source =
                format!("fn main() -> i64 {{ return if {expression} {{ 1 }} else {{ 0 }}; }}");
            assert_eq!(parse(&source).unwrap_err()[0].code, "DM2001");
        }
    }

    #[test]
    fn allows_mixed_precedence_comparison_and_equality() {
        assert!(parse("fn main() -> i64 { return if 1 < 2 == true { 1 } else { 0 }; }").is_ok());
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
    fn rejects_lone_bang_and_accepts_not_equal() {
        assert_eq!(
            parse("fn main() -> i64 { return if !true { 1 } else { 0 }; }").unwrap_err()[0].code,
            "DM1001"
        );
        assert!(parse("fn main() -> i64 { return if 1 != 2 { 1 } else { 0 }; }").is_ok());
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
    fn enforces_expression_node_limit() {
        let expression = (0..MAX_EXPRESSION_NODES)
            .map(|_| "1")
            .collect::<Vec<_>>()
            .join(" + ");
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
        assert_eq!(parse(&source).unwrap_err()[0].code, "DM1005");
    }
}
