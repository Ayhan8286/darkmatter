#![forbid(unsafe_code)]

pub mod v02;

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    fn join(self, other: Span) -> Span {
        Span {
            start: self.start,
            end: other.end,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub message: String,
    pub span: Option<Span>,
}

impl Diagnostic {
    fn new(code: &'static str, message: impl Into<String>, span: Option<Span>) -> Self {
        Self {
            code,
            message: message.into(),
            span,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum TokenKind {
    Fn,
    Let,
    Return,
    I64,
    Identifier(String),
    Integer(i64),
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Colon,
    Semicolon,
    Arrow,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Equal,
    Eof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Token {
    kind: TokenKind,
    span: Span,
}

const MAX_SOURCE_BYTES: usize = 1_048_576;
const MAX_TOKENS: usize = 65_536;
const MAX_EXPRESSION_NESTING: usize = 128;
const MAX_EXPRESSION_NODES: usize = 512;
const MAX_DIAGNOSTICS: usize = 64;

fn push_diagnostic(diagnostics: &mut Vec<Diagnostic>, diagnostic: Diagnostic) {
    if diagnostics.len() < MAX_DIAGNOSTICS {
        diagnostics.push(diagnostic);
    } else if diagnostics.len() == MAX_DIAGNOSTICS {
        diagnostics.push(Diagnostic::new(
            "DM9001",
            "diagnostic limit reached; further errors suppressed".to_owned(),
            diagnostic.span,
        ));
    }
}

fn lex(source: &str) -> (Vec<Token>, Vec<Diagnostic>) {
    let mut chars = source.char_indices().peekable();
    let mut tokens = Vec::new();
    let mut diagnostics = Vec::new();

    if source.len() > MAX_SOURCE_BYTES {
        push_diagnostic(
            &mut diagnostics,
            Diagnostic::new(
                "DM1003",
                format!("source file exceeds the {} byte limit", MAX_SOURCE_BYTES),
                Some(Span { start: 0, end: 1 }),
            ),
        );
        return (tokens, diagnostics);
    }

    while let Some((start, ch)) = chars.next() {
        if matches!(ch, ' ' | '\t' | '\n' | '\r') {
            continue;
        }

        if ch == '/' {
            if matches!(chars.peek(), Some((_, '/'))) {
                chars.next();
                while let Some((_, next)) = chars.peek().copied() {
                    if matches!(next, '\n' | '\r') {
                        break;
                    }
                    chars.next();
                }
                continue;
            }
            tokens.push(Token {
                kind: TokenKind::Slash,
                span: Span {
                    start,
                    end: start + 1,
                },
            });
        } else if ch.is_ascii_alphabetic() || ch == '_' {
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
                _ => TokenKind::Identifier(word.to_owned()),
            };
            tokens.push(Token {
                kind,
                span: Span { start, end },
            });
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
                Ok(value) => tokens.push(Token {
                    kind: TokenKind::Integer(value),
                    span: Span { start, end },
                }),
                Err(_) => push_diagnostic(
                    &mut diagnostics,
                    Diagnostic::new(
                        "DM1002",
                        format!(
                            "integer literal is outside the supported i64 literal range: {text}"
                        ),
                        Some(Span { start, end }),
                    ),
                ),
            }
        } else {
            let (kind, end) = match ch {
                '(' => (Some(TokenKind::LeftParen), start + 1),
                ')' => (Some(TokenKind::RightParen), start + 1),
                '{' => (Some(TokenKind::LeftBrace), start + 1),
                '}' => (Some(TokenKind::RightBrace), start + 1),
                ':' => (Some(TokenKind::Colon), start + 1),
                ';' => (Some(TokenKind::Semicolon), start + 1),
                '+' => (Some(TokenKind::Plus), start + 1),
                '*' => (Some(TokenKind::Star), start + 1),
                '%' => (Some(TokenKind::Percent), start + 1),
                '=' => (Some(TokenKind::Equal), start + 1),
                '-' if matches!(chars.peek(), Some((_, '>'))) => {
                    let (index, _) = chars.next().unwrap_or((start + 1, '>'));
                    (Some(TokenKind::Arrow), index + 1)
                }
                '-' => (Some(TokenKind::Minus), start + 1),
                _ => (None, start + ch.len_utf8()),
            };
            if let Some(kind) = kind {
                tokens.push(Token {
                    kind,
                    span: Span { start, end },
                });
            } else {
                push_diagnostic(
                    &mut diagnostics,
                    Diagnostic::new(
                        "DM1001",
                        format!("invalid character {ch:?}"),
                        Some(Span { start, end }),
                    ),
                );
            }
        }

        if tokens.len() > MAX_TOKENS {
            push_diagnostic(
                &mut diagnostics,
                Diagnostic::new(
                    "DM1004",
                    format!("source exceeds the {MAX_TOKENS} token limit"),
                    Some(Span {
                        start,
                        end: source.len(),
                    }),
                ),
            );
            tokens.clear();
            break;
        }
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span {
            start: source.len(),
            end: source.len(),
        },
    });
    (tokens, diagnostics)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ExprKind {
    Integer(i64),
    Name(String),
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Expr {
    kind: ExprKind,
    span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LetBinding {
    name: String,
    name_span: Span,
    value: Expr,
    span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedProgram {
    function_name: String,
    function_name_span: Span,
    bindings: Vec<LetBinding>,
    return_value: Expr,
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
    nesting: usize,
    expression_nodes: usize,
    diagnostics: Vec<Diagnostic>,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
            nesting: 0,
            expression_nodes: 0,
            diagnostics: Vec::new(),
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
        Diagnostic::new("DM2001", message, Some(self.current().span))
    }

    fn record_expression_node(&mut self) -> Result<(), Diagnostic> {
        if self.expression_nodes >= MAX_EXPRESSION_NODES {
            return Err(self.error(format!(
                "expression node limit ({MAX_EXPRESSION_NODES}) exceeded"
            )));
        }
        self.expression_nodes += 1;
        Ok(())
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

    fn synchronize_statement(&mut self) {
        loop {
            match self.current().kind {
                TokenKind::Semicolon => {
                    self.advance();
                    break;
                }
                TokenKind::Let | TokenKind::Return | TokenKind::RightBrace | TokenKind::Eof => {
                    break;
                }
                _ => {
                    self.advance();
                }
            }
        }
    }

    fn parse_program(&mut self) -> Result<ParsedProgram, Diagnostic> {
        self.expect(TokenKind::Fn, "'fn'")?;
        let (function_name, function_name_span) = self.identifier()?;
        self.expect(TokenKind::LeftParen, "'('")?;
        self.expect(
            TokenKind::RightParen,
            "')' (v0.1 functions take no parameters)",
        )?;
        self.expect(TokenKind::Arrow, "'->'")?;
        self.expect(TokenKind::I64, "'i64' return type")?;
        self.expect(TokenKind::LeftBrace, "'{'")?;

        let mut bindings = Vec::new();
        while matches!(self.current().kind, TokenKind::Let) {
            match self.parse_let() {
                Ok(binding) => bindings.push(binding),
                Err(error) => {
                    push_diagnostic(&mut self.diagnostics, error);
                    self.synchronize_statement();
                }
            }
        }

        if matches!(self.current().kind, TokenKind::Eof) {
            if let Some(error) = self.diagnostics.first() {
                return Err(error.clone());
            }
        }

        if matches!(self.current().kind, TokenKind::RightBrace) {
            return Err(Diagnostic::new(
                "DM2002",
                "function body must end with a return statement",
                Some(self.current().span),
            ));
        }

        self.expect(TokenKind::Return, "'return'")?;
        let return_value = self.parse_expression()?;
        self.expect(TokenKind::Semicolon, "';' after return expression")?;
        self.expect(TokenKind::RightBrace, "'}' after return statement")?;
        self.expect(TokenKind::Eof, "end of file")?;

        if let Some(error) = self.diagnostics.first() {
            return Err(error.clone());
        }
        Ok(ParsedProgram {
            function_name,
            function_name_span,
            bindings,
            return_value,
        })
    }

    fn parse_let(&mut self) -> Result<LetBinding, Diagnostic> {
        let start = self.expect(TokenKind::Let, "'let'")?.span;
        let (name, name_span) = self.identifier()?;
        self.expect(TokenKind::Equal, "'='")?;
        let value = self.parse_expression()?;
        let end = self
            .expect(TokenKind::Semicolon, "';' after let binding")?
            .span;
        Ok(LetBinding {
            name,
            name_span,
            value,
            span: start.join(end),
        })
    }

    fn parse_expression(&mut self) -> Result<Expr, Diagnostic> {
        self.parse_additive()
    }

    fn parse_additive(&mut self) -> Result<Expr, Diagnostic> {
        let mut expression = self.parse_multiplicative()?;
        loop {
            let op = match self.current().kind {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Subtract,
                _ => break,
            };
            self.record_expression_node()?;
            let operator_span = self.advance().span;
            let right = self.parse_multiplicative()?;
            let span = expression.span.join(right.span);
            expression = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(expression),
                    right: Box::new(right),
                    operator_span,
                },
                span,
            };
        }
        Ok(expression)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, Diagnostic> {
        let mut expression = self.parse_unary()?;
        loop {
            let op = match self.current().kind {
                TokenKind::Star => BinaryOp::Multiply,
                TokenKind::Slash => BinaryOp::Divide,
                TokenKind::Percent => BinaryOp::Remainder,
                _ => break,
            };
            self.record_expression_node()?;
            let operator_span = self.advance().span;
            let right = self.parse_unary()?;
            let span = expression.span.join(right.span);
            expression = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(expression),
                    right: Box::new(right),
                    operator_span,
                },
                span,
            };
        }
        Ok(expression)
    }

    fn parse_unary(&mut self) -> Result<Expr, Diagnostic> {
        if matches!(self.current().kind, TokenKind::Minus) {
            self.record_expression_node()?;
            let operator = self.advance();
            let value = self.parse_primary()?;
            let span = operator.span.join(value.span);
            return Ok(Expr {
                kind: ExprKind::Negate {
                    value: Box::new(value),
                    operator_span: operator.span,
                },
                span,
            });
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, Diagnostic> {
        match self.current().kind.clone() {
            TokenKind::Integer(value) => {
                self.record_expression_node()?;
                let token = self.advance();
                Ok(Expr {
                    kind: ExprKind::Integer(value),
                    span: token.span,
                })
            }
            TokenKind::Identifier(name) => {
                self.record_expression_node()?;
                let token = self.advance();
                Ok(Expr {
                    kind: ExprKind::Name(name),
                    span: token.span,
                })
            }
            TokenKind::LeftParen => {
                let open = self.advance();
                if self.nesting >= MAX_EXPRESSION_NESTING {
                    return Err(self.error(format!(
                        "expression nesting limit ({MAX_EXPRESSION_NESTING}) exceeded"
                    )));
                }
                self.nesting += 1;
                let parsed = self.parse_expression();
                self.nesting -= 1;
                let mut expression = parsed?;
                let close = self.expect(TokenKind::RightParen, "')'")?;
                expression.span = open.span.join(close.span);
                Ok(expression)
            }
            _ => Err(self.error("expected an integer, identifier, or parenthesized expression")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    I64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypedExprKind {
    Constant(i64),
    Local(usize),
    Negate {
        value: Box<TypedExpr>,
        operator_span: Span,
    },
    Binary {
        op: BinaryOpPublic,
        left: Box<TypedExpr>,
        right: Box<TypedExpr>,
        operator_span: Span,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOpPublic {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedExpr {
    pub kind: TypedExprKind,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedBinding {
    pub slot: usize,
    pub name: String,
    pub value: TypedExpr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedProgram {
    pub bindings: Vec<TypedBinding>,
    pub return_value: TypedExpr,
}

fn resolve_expression(
    expression: &Expr,
    names: &HashMap<String, usize>,
) -> Result<TypedExpr, Diagnostic> {
    let kind = match &expression.kind {
        ExprKind::Integer(value) => TypedExprKind::Constant(*value),
        ExprKind::Name(name) => {
            let slot = names.get(name).copied().ok_or_else(|| {
                Diagnostic::new(
                    "DM3003",
                    format!("unresolved identifier '{name}'"),
                    Some(expression.span),
                )
            })?;
            TypedExprKind::Local(slot)
        }
        ExprKind::Negate {
            value,
            operator_span,
        } => TypedExprKind::Negate {
            value: Box::new(resolve_expression(value, names)?),
            operator_span: *operator_span,
        },
        ExprKind::Binary {
            op,
            left,
            right,
            operator_span,
        } => {
            let public_op = match op {
                BinaryOp::Add => BinaryOpPublic::Add,
                BinaryOp::Subtract => BinaryOpPublic::Subtract,
                BinaryOp::Multiply => BinaryOpPublic::Multiply,
                BinaryOp::Divide => BinaryOpPublic::Divide,
                BinaryOp::Remainder => BinaryOpPublic::Remainder,
            };
            TypedExprKind::Binary {
                op: public_op,
                left: Box::new(resolve_expression(left, names)?),
                right: Box::new(resolve_expression(right, names)?),
                operator_span: *operator_span,
            }
        }
    };
    Ok(TypedExpr {
        kind,
        ty: Type::I64,
        span: expression.span,
    })
}

pub fn verify(program: &TypedProgram) -> Result<(), String> {
    fn verify_expr(expression: &TypedExpr, available: usize) -> Result<(), String> {
        if expression.ty != Type::I64 {
            return Err("v0.1 IR expression has a non-i64 type".to_owned());
        }
        match &expression.kind {
            TypedExprKind::Constant(_) => Ok(()),
            TypedExprKind::Local(slot) if *slot < available => Ok(()),
            TypedExprKind::Local(slot) => {
                Err(format!("IR references unavailable local slot {slot}"))
            }
            TypedExprKind::Negate { value, .. } => verify_expr(value, available),
            TypedExprKind::Binary { left, right, .. } => {
                verify_expr(left, available)?;
                verify_expr(right, available)
            }
        }
    }

    for (expected_slot, binding) in program.bindings.iter().enumerate() {
        if binding.slot != expected_slot {
            return Err(format!(
                "IR local slots must be contiguous: expected {expected_slot}, found {}",
                binding.slot
            ));
        }
        verify_expr(&binding.value, expected_slot)?;
    }
    verify_expr(&program.return_value, program.bindings.len())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeError {
    pub code: &'static str,
    pub message: String,
    pub span: Span,
}

fn evaluate(expression: &TypedExpr, locals: &[i64]) -> Result<i64, RuntimeError> {
    match &expression.kind {
        TypedExprKind::Constant(value) => Ok(*value),
        TypedExprKind::Local(slot) => locals.get(*slot).copied().ok_or_else(|| RuntimeError {
            code: "DM5001",
            message: format!("verified IR referenced missing local slot {slot}"),
            span: expression.span,
        }),
        TypedExprKind::Negate {
            value,
            operator_span,
        } => {
            let value = evaluate(value, locals)?;
            value.checked_neg().ok_or_else(|| RuntimeError {
                code: "DM4001",
                message: "integer negation overflow".to_owned(),
                span: *operator_span,
            })
        }
        TypedExprKind::Binary {
            op,
            left,
            right,
            operator_span,
        } => {
            let left = evaluate(left, locals)?;
            let right = evaluate(right, locals)?;
            let failure = |message: &str| RuntimeError {
                code: "DM4001",
                message: message.to_owned(),
                span: *operator_span,
            };
            match op {
                BinaryOpPublic::Add => left
                    .checked_add(right)
                    .ok_or_else(|| failure("integer addition overflow")),
                BinaryOpPublic::Subtract => left
                    .checked_sub(right)
                    .ok_or_else(|| failure("integer subtraction overflow")),
                BinaryOpPublic::Multiply => left
                    .checked_mul(right)
                    .ok_or_else(|| failure("integer multiplication overflow")),
                BinaryOpPublic::Divide => {
                    if right == 0 {
                        Err(RuntimeError {
                            code: "DM4002",
                            message: "division by zero".to_owned(),
                            span: *operator_span,
                        })
                    } else {
                        left.checked_div(right)
                            .ok_or_else(|| failure("integer division overflow"))
                    }
                }
                BinaryOpPublic::Remainder => {
                    if right == 0 {
                        Err(RuntimeError {
                            code: "DM4003",
                            message: "remainder by zero".to_owned(),
                            span: *operator_span,
                        })
                    } else {
                        left.checked_rem(right)
                            .ok_or_else(|| failure("integer remainder overflow"))
                    }
                }
            }
        }
    }
}

pub fn interpret(program: &TypedProgram) -> Result<i64, RuntimeError> {
    verify(program).map_err(|message| RuntimeError {
        code: "DM5001",
        message,
        span: program.return_value.span,
    })?;

    let mut locals = Vec::with_capacity(program.bindings.len());
    for binding in &program.bindings {
        let value = evaluate(&binding.value, &locals)?;
        locals.push(value);
    }
    evaluate(&program.return_value, &locals)
}

pub fn compile_diagnostics(source: &str) -> Result<TypedProgram, Vec<Diagnostic>> {
    let (tokens, lexical_diagnostics) = lex(source);
    if !lexical_diagnostics.is_empty() {
        return Err(lexical_diagnostics);
    }

    let mut parser = Parser::new(tokens);
    let parsed = match parser.parse_program() {
        Ok(parsed) => parsed,
        Err(error) => {
            if parser.diagnostics.is_empty() {
                return Err(vec![error]);
            }
            let mut errors = parser.diagnostics;
            if !errors.contains(&error) {
                push_diagnostic(&mut errors, error);
            }
            return Err(errors);
        }
    };

    let mut diagnostics = Vec::new();
    if parsed.function_name != "main" {
        push_diagnostic(
            &mut diagnostics,
            Diagnostic::new(
                "DM3001",
                "the only v0.1 function must be named 'main'",
                Some(parsed.function_name_span),
            ),
        );
    }

    let mut names = HashMap::new();
    let mut bindings = Vec::with_capacity(parsed.bindings.len());
    for binding in parsed.bindings {
        let is_duplicate = names.contains_key(&binding.name);
        if is_duplicate {
            push_diagnostic(
                &mut diagnostics,
                Diagnostic::new(
                    "DM3002",
                    format!("duplicate local binding '{}'", binding.name),
                    Some(binding.name_span),
                ),
            );
        }
        match resolve_expression(&binding.value, &names) {
            Ok(value) if !is_duplicate => {
                let slot = bindings.len();
                names.insert(binding.name.clone(), slot);
                bindings.push(TypedBinding {
                    slot,
                    name: binding.name,
                    value,
                    span: binding.span,
                });
            }
            Ok(_) => {}
            Err(error) => {
                push_diagnostic(&mut diagnostics, error);
                // A declaration still introduces its name even when its initializer is
                // invalid. Reserve a placeholder slot so later references do not create
                // misleading unresolved-name cascades. No IR is emitted if any error exists.
                if !is_duplicate {
                    names.insert(binding.name, bindings.len());
                }
            }
        }
    }

    let return_value = match resolve_expression(&parsed.return_value, &names) {
        Ok(value) => value,
        Err(error) => {
            push_diagnostic(&mut diagnostics, error);
            return Err(diagnostics);
        }
    };

    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }

    let program = TypedProgram {
        bindings,
        return_value,
    };
    verify(&program).map_err(|message| {
        vec![Diagnostic::new(
            "DM5001",
            format!("internal typed IR verification failed: {message}"),
            None,
        )]
    })?;
    Ok(program)
}

/// Compatibility API returning the first diagnostic.
pub fn compile(source: &str) -> Result<TypedProgram, Diagnostic> {
    compile_diagnostics(source).map_err(|mut diagnostics| {
        if diagnostics.is_empty() {
            Diagnostic::new("DM5001", "compilation failed without a diagnostic", None)
        } else {
            diagnostics.remove(0)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(source: &str) -> Result<i64, String> {
        let program = compile(source).map_err(|error| error.code.to_owned())?;
        interpret(&program).map_err(|error| error.code.to_owned())
    }

    #[test]
    fn reports_unexpected_eof_without_panicking() {
        let errors = compile_diagnostics("fn main() -> i64 { let value = 1 +").unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].code, "DM2001");
        assert_eq!(
            errors[0].span.unwrap().start,
            "fn main() -> i64 { let value = 1 +".len()
        );
    }

    #[test]
    fn reports_multiple_independent_lexical_errors() {
        let errors = compile_diagnostics("fn main() -> i64 { return @ + #; }").unwrap_err();
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[0].code, "DM1001");
        assert_eq!(errors[1].code, "DM1001");
        assert!(errors[0].span.unwrap().start < errors[1].span.unwrap().start);
    }

    #[test]
    fn recovers_at_statement_boundaries_and_reports_multiple_syntax_errors() {
        let source = "fn main() -> i64 { let first = ; let second = ; return 0; }";
        let errors = compile_diagnostics(source).unwrap_err();
        assert_eq!(errors.len(), 2);
        assert!(errors.iter().all(|error| error.code == "DM2001"));
        assert!(errors[0].span.unwrap().start < errors[1].span.unwrap().start);
    }

    #[test]
    fn caps_diagnostic_count_and_reports_suppression() {
        let source = format!("fn main() -> i64 {{ return {}; }}", "@".repeat(100));
        let errors = compile_diagnostics(&source).unwrap_err();
        assert_eq!(errors.len(), MAX_DIAGNOSTICS + 1);
        assert_eq!(errors.last().unwrap().code, "DM9001");
    }

    #[test]
    fn lexical_error_spans_preserve_utf8_byte_offsets() {
        let source = "fn main() -> i64 { return 1 + é; }";
        let errors = compile_diagnostics(source).unwrap_err();
        let error = errors.iter().find(|error| error.code == "DM1001").unwrap();
        let start = source.find('é').unwrap();
        assert_eq!(
            error.span,
            Some(Span {
                start,
                end: start + 'é'.len_utf8(),
            })
        );
    }

    #[test]
    fn reports_duplicate_and_unresolved_errors_in_same_binding() {
        let source = "fn main() -> i64 { let value = 1; let value = missing; return 0; }";
        let errors = compile_diagnostics(source).unwrap_err();
        assert_eq!(errors.len(), 2);
        assert!(errors.iter().any(|error| error.code == "DM3002"));
        assert!(errors.iter().any(|error| error.code == "DM3003"));
    }

    #[test]
    fn invalid_initializer_does_not_cascade_into_unresolved_name_errors() {
        let errors = compile_diagnostics(
            "fn main() -> i64 { let broken = missing; let later = broken + 1; return 0; }",
        )
        .unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].code, "DM3003");
        assert!(errors[0].message.contains("missing"));
    }

    #[test]
    fn reports_multiple_independent_semantic_errors() {
        let errors = compile_diagnostics(
            "fn main() -> i64 { let first = missing; let second = absent; return 0; }",
        )
        .unwrap_err();
        assert_eq!(errors.len(), 2);
        assert!(errors.iter().all(|error| error.code == "DM3003"));
    }

    #[test]
    fn rejects_source_larger_than_documented_limit() {
        let source = " ".repeat(MAX_SOURCE_BYTES + 1);
        let errors = compile_diagnostics(&source).unwrap_err();
        assert_eq!(errors[0].code, "DM1003");
    }

    #[test]
    fn rejects_token_count_larger_than_documented_limit() {
        let source = format!(
            "fn main() -> i64 {{ return {}; }}",
            "1+".repeat(MAX_TOKENS / 2)
        );
        let errors = compile_diagnostics(&source).unwrap_err();
        assert!(errors.iter().any(|error| error.code == "DM1004"));
    }

    #[test]
    fn declarations_and_entry_name_do_not_consume_expression_node_budget() {
        let source = "fn main() -> i64 { let value = 1; return value; }";
        assert_eq!(run(source), Ok(1));
    }

    #[test]
    fn rejects_expression_tree_larger_than_configured_limit() {
        let expression = (0..MAX_EXPRESSION_NODES)
            .map(|_| "1")
            .collect::<Vec<_>>()
            .join(" + ");
        let source = format!("fn main() -> i64 {{ return {expression}; }}");
        let errors = compile_diagnostics(&source).unwrap_err();
        assert_eq!(errors[0].code, "DM2001");
        assert!(errors[0].message.contains("expression node limit"));
    }

    #[test]
    fn rejects_excessive_parenthesis_nesting_at_configured_limit() {
        let depth = MAX_EXPRESSION_NESTING + 1;
        let source = format!(
            "fn main() -> i64 {{ return {}1{}; }}",
            "(".repeat(depth),
            ")".repeat(depth)
        );
        let errors = compile_diagnostics(&source).unwrap_err();
        assert_eq!(errors[0].code, "DM2001");
        assert!(errors[0].message.contains("nesting limit"));
    }

    #[test]
    fn evaluates_basic_program() {
        assert_eq!(
            run("fn main() -> i64 { let answer = 40 + 2; return answer; }"),
            Ok(42)
        );
    }

    #[test]
    fn respects_precedence_and_parentheses() {
        assert_eq!(
            run("fn main() -> i64 { return (2 + 3) * 4 - 6 / 2; }"),
            Ok(17)
        );
    }

    #[test]
    fn division_truncates_toward_zero() {
        assert_eq!(run("fn main() -> i64 { return -7 / 3; }"), Ok(-2));
    }

    #[test]
    fn remainder_has_dividend_sign() {
        assert_eq!(run("fn main() -> i64 { return -7 % 3; }"), Ok(-1));
    }

    #[test]
    fn rejects_unresolved_names() {
        assert_eq!(
            run("fn main() -> i64 { return missing; }"),
            Err("DM3003".to_owned())
        );
    }

    #[test]
    fn rejects_duplicate_bindings() {
        assert_eq!(
            run("fn main() -> i64 { let value = 1; let value = 2; return value; }"),
            Err("DM3002".to_owned())
        );
    }

    #[test]
    fn rejects_use_before_declaration() {
        assert_eq!(
            run("fn main() -> i64 { let first = second; let second = 2; return first; }"),
            Err("DM3003".to_owned())
        );
    }

    #[test]
    fn reports_missing_return() {
        let error = compile("fn main() -> i64 { let value = 1; }").unwrap_err();
        assert_eq!(error.code, "DM2002");
    }

    #[test]
    fn reports_overflow() {
        assert_eq!(
            run("fn main() -> i64 { let maximum = 9223372036854775807; return maximum + 1; }"),
            Err("DM4001".to_owned())
        );
    }

    #[test]
    fn reports_division_by_zero() {
        assert_eq!(
            run("fn main() -> i64 { return 10 / (3 - 3); }"),
            Err("DM4002".to_owned())
        );
    }

    #[test]
    fn reports_remainder_by_zero() {
        assert_eq!(
            run("fn main() -> i64 { return 10 % 0; }"),
            Err("DM4003".to_owned())
        );
    }

    #[test]
    fn comments_are_ignored() {
        assert_eq!(run("// hello\nfn main() -> i64 { return 42; }"), Ok(42));
    }

    #[test]
    fn minimum_i64_is_representable_by_arithmetic() {
        assert_eq!(
            run("fn main() -> i64 { return -9223372036854775807 - 1; }"),
            Ok(i64::MIN)
        );
    }

    #[test]
    fn negating_minimum_i64_overflows() {
        assert_eq!(
            run("fn main() -> i64 { return -(-9223372036854775807 - 1); }"),
            Err("DM4001".to_owned())
        );
    }

    #[test]
    fn rejects_non_main_entry_function() {
        let error = compile("fn start() -> i64 { return 0; }").unwrap_err();
        assert_eq!(error.code, "DM3001");
    }

    #[test]
    fn rejects_out_of_range_integer_literal() {
        let error = compile("fn main() -> i64 { return 9223372036854775808; }").unwrap_err();
        assert_eq!(error.code, "DM1002");
    }

    #[test]
    fn rejects_chained_unary_minus_without_parentheses() {
        let error = compile("fn main() -> i64 { return --1; }").unwrap_err();
        assert_eq!(error.code, "DM2001");
    }

    #[test]
    fn arithmetic_operators_are_left_associative() {
        assert_eq!(run("fn main() -> i64 { return 20 - 5 - 3; }"), Ok(12));
        assert_eq!(run("fn main() -> i64 { return 24 / 4 / 2; }"), Ok(3));
    }

    #[test]
    fn verifier_rejects_forward_or_unavailable_local_slot() {
        let span = Span { start: 0, end: 1 };
        let invalid_local = TypedExpr {
            kind: TypedExprKind::Local(0),
            ty: Type::I64,
            span,
        };
        let program = TypedProgram {
            bindings: vec![TypedBinding {
                slot: 0,
                name: "first".to_owned(),
                value: invalid_local.clone(),
                span,
            }],
            return_value: invalid_local,
        };
        assert!(
            verify(&program)
                .unwrap_err()
                .contains("unavailable local slot")
        );
    }

    #[test]
    fn verifier_rejects_non_contiguous_slots() {
        let span = Span { start: 0, end: 1 };
        let constant = TypedExpr {
            kind: TypedExprKind::Constant(1),
            ty: Type::I64,
            span,
        };
        let program = TypedProgram {
            bindings: vec![TypedBinding {
                slot: 2,
                name: "value".to_owned(),
                value: constant.clone(),
                span,
            }],
            return_value: constant,
        };
        assert!(verify(&program).unwrap_err().contains("contiguous"));
    }

    #[test]
    fn rejects_function_parameters_in_v0_1() {
        let error = compile("fn main(value: i64) -> i64 { return value; }").unwrap_err();
        assert_eq!(error.code, "DM2001");
    }

    #[test]
    fn rejects_non_ascii_identifiers_with_utf8_byte_spans() {
        let source = "fn main() -> i64 { let café = 1; return 0; }";
        let error = compile(source).unwrap_err();
        let start = source.find('é').unwrap();
        assert_eq!(
            error.span,
            Some(Span {
                start,
                end: start + 'é'.len_utf8(),
            })
        );
    }

    #[test]
    fn runtime_arithmetic_error_points_to_operator() {
        let source = "fn main() -> i64 { return 1 / 0; }";
        let program = compile(source).unwrap();
        let error = interpret(&program).unwrap_err();
        assert_eq!(&source[error.span.start..error.span.end], "/");
    }

    #[test]
    fn rejects_excessive_parenthesis_nesting() {
        let depth = 257;
        let source = format!(
            "fn main() -> i64 {{ return {}1{}; }}",
            "(".repeat(depth),
            ")".repeat(depth)
        );
        let error = compile(&source).unwrap_err();
        assert_eq!(error.code, "DM2001");
        assert!(error.message.contains("nesting limit"));
    }

    #[test]
    fn division_minimum_by_negative_one_overflows() {
        assert_eq!(
            run(
                "fn main() -> i64 { let minimum = -9223372036854775807 - 1; return minimum / -1; }"
            ),
            Err("DM4001".to_owned())
        );
    }

    #[test]
    fn remainder_minimum_by_negative_one_overflows() {
        assert_eq!(
            run(
                "fn main() -> i64 { let minimum = -9223372036854775807 - 1; return minimum % -1; }"
            ),
            Err("DM4001".to_owned())
        );
    }

    #[test]
    fn rejects_statements_after_return() {
        let error = compile("fn main() -> i64 { return 1; let later = 2; }").unwrap_err();
        assert_eq!(error.code, "DM2001");
    }

    #[test]
    fn accepts_maximum_i64_and_leading_zero_literals() {
        assert_eq!(
            run("fn main() -> i64 { return 9223372036854775807; }"),
            Ok(i64::MAX)
        );
        assert_eq!(run("fn main() -> i64 { return 0007; }"), Ok(7));
    }

    #[test]
    fn rejects_minimum_i64_written_as_one_negative_literal() {
        let error = compile("fn main() -> i64 { return -9223372036854775808; }").unwrap_err();
        assert_eq!(error.code, "DM1002");
    }

    #[test]
    fn subtraction_and_multiplication_overflow_are_checked() {
        assert_eq!(
            run("fn main() -> i64 { return 9223372036854775807 - -1; }"),
            Err("DM4001".to_owned())
        );
        assert_eq!(
            run("fn main() -> i64 { return 9223372036854775807 * 2; }"),
            Err("DM4001".to_owned())
        );
    }

    #[test]
    fn division_and_remainder_signs_follow_truncation_toward_zero() {
        assert_eq!(run("fn main() -> i64 { return 7 / -3; }"), Ok(-2));
        assert_eq!(run("fn main() -> i64 { return 7 % -3; }"), Ok(1));
        assert_eq!(run("fn main() -> i64 { return -7 % -3; }"), Ok(-1));
    }

    #[test]
    fn evaluates_left_operand_before_right_operand() {
        let source = "fn main() -> i64 { return (9223372036854775807 + 1) + (1 / 0); }";
        let program = compile(source).unwrap();
        let error = interpret(&program).unwrap_err();
        assert_eq!(error.code, "DM4001");
        let first_plus = source.find('+').unwrap();
        assert_eq!(error.span.start, first_plus);
        assert_eq!(&source[error.span.start..error.span.end], "+");
    }

    #[test]
    fn unicode_inside_line_comments_is_ignored_even_at_eof() {
        assert_eq!(
            run("// café 🪐\r\nfn main() -> i64 { return 7; } // fin"),
            Ok(7)
        );
    }

    #[test]
    fn accepts_crlf_and_tabs_as_whitespace() {
        let source = "fn main() -> i64 {\r\n\tlet value = 20 + 22;\r\n\treturn value;\r\n}";
        assert_eq!(run(source), Ok(42));
    }

    #[test]
    fn rejects_multiple_functions_and_assignment_in_v0_1() {
        let multiple = "fn main() -> i64 { return 0; } fn other() -> i64 { return 1; }";
        assert_eq!(compile(multiple).unwrap_err().code, "DM2001");

        let assignment = "fn main() -> i64 { let value = 1; value = 2; return value; }";
        assert_eq!(compile(assignment).unwrap_err().code, "DM2001");
    }

    #[test]
    fn identifiers_are_case_sensitive_and_keywords_are_reserved() {
        let case_sensitive = "fn main() -> i64 { let value = 1; return Value; }";
        assert_eq!(compile(case_sensitive).unwrap_err().code, "DM3003");

        let reserved = "fn main() -> i64 { let return = 1; return 0; }";
        assert_eq!(compile(reserved).unwrap_err().code, "DM2001");
    }

    #[test]
    fn semantic_and_syntax_diagnostics_point_to_primary_tokens() {
        let semantic = "fn main() -> i64 { return missing; }";
        let semantic_error = compile(semantic).unwrap_err();
        let missing = semantic.find("missing").unwrap();
        assert_eq!(
            semantic_error.span,
            Some(Span {
                start: missing,
                end: missing + "missing".len(),
            })
        );

        let syntax = "fn main() -> i64 { return 1 }";
        let syntax_error = compile(syntax).unwrap_err();
        let close_brace = syntax.find('}').unwrap();
        assert_eq!(
            syntax_error.span,
            Some(Span {
                start: close_brace,
                end: close_brace + 1,
            })
        );
    }

    #[test]
    fn expresses_minimum_i64_through_checked_arithmetic() {
        let source = "fn main() -> i64 { return -9223372036854775807 - 1; }";
        assert_eq!(run(source), Ok(i64::MIN));
    }

    #[test]
    fn negating_minimum_i64_is_a_runtime_overflow() {
        let source = "fn main() -> i64 { return -(-9223372036854775807 - 1); }";
        assert_eq!(run(source), Err("DM4001".to_owned()));
    }

    #[test]
    fn minimum_i64_divided_by_negative_one_overflows() {
        let source = "fn main() -> i64 { return (-9223372036854775807 - 1) / -1; }";
        assert_eq!(run(source), Err("DM4001".to_owned()));
    }

    #[test]
    fn minimum_i64_remainder_negative_one_overflows() {
        let source = "fn main() -> i64 { return (-9223372036854775807 - 1) % -1; }";
        assert_eq!(run(source), Err("DM4001".to_owned()));
    }

    #[test]
    fn additive_and_multiplicative_operators_are_left_associative() {
        assert_eq!(run("fn main() -> i64 { return 20 - 5 - 3; }"), Ok(12));
        assert_eq!(run("fn main() -> i64 { return 24 / 4 / 2; }"), Ok(3));
        assert_eq!(run("fn main() -> i64 { return 20 % 6 % 4; }"), Ok(2));
    }

    #[test]
    fn parenthesized_unary_negation_is_valid_but_chained_prefix_is_not() {
        assert_eq!(run("fn main() -> i64 { return -(-1); }"), Ok(1));
        assert_eq!(
            compile("fn main() -> i64 { return --1; }")
                .unwrap_err()
                .code,
            "DM2001"
        );
    }

    #[test]
    fn non_ascii_outside_comments_has_exact_utf8_byte_span() {
        let source = "fn main() -> i64 { return é; }";
        let error = compile(source).unwrap_err();
        let start = source.find('é').unwrap();
        assert_eq!(error.code, "DM1001");
        assert_eq!(
            error.span,
            Some(Span {
                start,
                end: start + 'é'.len_utf8(),
            })
        );
    }

    #[test]
    fn comments_end_at_crlf_and_eof_without_consuming_next_line() {
        let source = "// start 🛰\r\nfn main() -> i64 { // inline\r\n return 42; } // eof";
        assert_eq!(run(source), Ok(42));
    }

    #[test]
    fn runtime_errors_point_to_the_operator_that_failed() {
        let cases = [
            ("fn main() -> i64 { return 10 / 0; }", "/", "DM4002"),
            ("fn main() -> i64 { return 10 % 0; }", "%", "DM4003"),
            (
                "fn main() -> i64 { return -(-9223372036854775807 - 1); }",
                "-",
                "DM4001",
            ),
            (
                "fn main() -> i64 { return (-9223372036854775807 - 1) / -1; }",
                "/",
                "DM4001",
            ),
            (
                "fn main() -> i64 { return (-9223372036854775807 - 1) % -1; }",
                "%",
                "DM4001",
            ),
        ];

        for (source, operator, expected_code) in cases {
            let program = compile(source).expect("source should compile");
            let error = interpret(&program).expect_err("case should fail at runtime");
            assert_eq!(error.code, expected_code);
            assert_eq!(
                &source[error.span.start..error.span.end],
                operator,
                "wrong primary span for {source}"
            );
        }
    }

    #[test]
    fn out_of_range_integer_diagnostic_covers_the_literal() {
        let source = "fn main() -> i64 { return 9223372036854775808; }";
        let error = compile(source).unwrap_err();
        let start = source.find("9223372036854775808").unwrap();
        assert_eq!(error.code, "DM1002");
        assert_eq!(
            error.span,
            Some(Span {
                start,
                end: start + "9223372036854775808".len(),
            })
        );
    }

    #[test]
    fn duplicate_binding_diagnostic_points_to_the_second_declaration() {
        let source = "fn main() -> i64 { let value = 1; let value = 2; return value; }";
        let error = compile(source).unwrap_err();
        let second = source.match_indices("value").nth(1).unwrap().0;
        assert_eq!(error.code, "DM3002");
        assert_eq!(
            error.span,
            Some(Span {
                start: second,
                end: second + "value".len(),
            })
        );
    }

    #[test]
    fn rejects_unsupported_control_flow_and_mutability_syntax() {
        let cases = [
            "fn main() -> i64 { if 1 { return 1; } return 0; }",
            "fn main() -> i64 { while 1 { return 1; } return 0; }",
            "fn main() -> i64 { let mut value = 1; return value; }",
        ];

        for source in cases {
            let errors = compile_diagnostics(source).unwrap_err();
            assert!(
                errors.iter().any(|error| error.code == "DM2001"),
                "expected a syntax diagnostic for unsupported source: {source}"
            );
        }
    }

    #[test]
    fn boolean_words_are_not_literals_in_v0_1() {
        let source = "fn main() -> i64 { return true; }";
        let error = compile(source).unwrap_err();
        assert_eq!(error.code, "DM3003");
    }

    #[test]
    fn rejects_wrong_return_type_and_empty_source() {
        let wrong_type = "fn main() -> i32 { return 0; }";
        assert!(compile(wrong_type).is_err());
        assert!(compile("").is_err());
    }

    #[test]
    fn lone_carriage_return_is_whitespace_not_a_line_break() {
        let source = "fn main() -> i64 {\rlet value = 20 + 22;\rreturn value;\r}";
        assert_eq!(run(source), Ok(42));
    }

    #[test]
    fn rejects_block_comments_and_non_decimal_integer_forms() {
        let cases = [
            "fn main() -> i64 { /* no block comments */ return 0; }",
            "fn main() -> i64 { return 1_000; }",
            "fn main() -> i64 { return 0x10; }",
            "fn main() -> i64 { return 1.0; }",
            "fn main() -> i64 { return 1i64; }",
        ];

        for source in cases {
            assert!(
                compile(source).is_err(),
                "unsupported lexical form unexpectedly compiled: {source}"
            );
        }
    }

    #[test]
    fn arrow_token_and_exact_entry_signature_compile() {
        assert_eq!(run("fn main() -> i64 { return 42; }"), Ok(42));
    }

    #[test]
    fn verifier_checks_unavailable_locals_nested_inside_expressions() {
        let span = Span { start: 0, end: 1 };
        let invalid_expression = TypedExpr {
            kind: TypedExprKind::Binary {
                op: BinaryOpPublic::Add,
                left: Box::new(TypedExpr {
                    kind: TypedExprKind::Constant(1),
                    ty: Type::I64,
                    span,
                }),
                right: Box::new(TypedExpr {
                    kind: TypedExprKind::Local(0),
                    ty: Type::I64,
                    span,
                }),
                operator_span: span,
            },
            ty: Type::I64,
            span,
        };
        let program = TypedProgram {
            bindings: vec![TypedBinding {
                slot: 0,
                name: "first".to_owned(),
                value: invalid_expression,
                span,
            }],
            return_value: TypedExpr {
                kind: TypedExprKind::Constant(0),
                ty: Type::I64,
                span,
            },
        };

        assert!(
            verify(&program)
                .unwrap_err()
                .contains("unavailable local slot")
        );
    }
}

// Isolated test-only research prototype; not part of the language pipeline.
#[cfg(test)]
mod v03_layout_probe;

// Isolated test-only bounded storage and copy prototype.
#[cfg(test)]
mod v03_arena_probe;

// Isolated test-only frame lifetime and aggregate-budget prototype.
#[cfg(test)]
mod v03_frame_probe;

// Isolated test-only unified concurrent resource-ledger prototype.
#[cfg(test)]
mod v03_budget_probe;

// Isolated test-only scoped execution-machine prototype.
#[cfg(test)]
mod v03_machine_probe;

// Isolated test-only single-arena execution-storage prototype.
#[cfg(test)]
mod v03_flat_arena_probe;

// Shared deterministic workloads used by both v0.3 storage research probes.
#[cfg(test)]
mod v03_workload_matrix;

// Fixed-size allocation-growth instrumentation shared by v0.3 research probes.
#[cfg(test)]
mod v03_growth_probe;
