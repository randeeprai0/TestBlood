use num_bigint::{BigInt, Sign};
use num_traits::Zero;
use std::collections::HashMap;
use std::fmt;
use std::io::{self, Write};

#[derive(Debug)]
pub struct BloodError {
    message: String,
    incomplete: bool,
}

impl BloodError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            incomplete: false,
        }
    }

    fn incomplete(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            incomplete: true,
        }
    }

    pub fn is_incomplete(&self) -> bool {
        self.incomplete
    }
}

impl fmt::Display for BloodError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for BloodError {}

impl From<io::Error> for BloodError {
    fn from(error: io::Error) -> Self {
        Self::new(error.to_string())
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(BigInt),
    String(String),
    Ident(String),
    Symbol(String),
    Eof,
}

struct Lexer {
    source: Vec<char>,
    position: usize,
}

impl Lexer {
    fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            position: 0,
        }
    }

    fn tokenize(&mut self) -> Result<Vec<Token>, BloodError> {
        let mut tokens = Vec::new();
        while self.position < self.source.len() {
            let character = self.source[self.position];
            if character.is_whitespace() {
                self.position += 1;
            } else if character == '#' {
                while self.position < self.source.len() && self.source[self.position] != '\n' {
                    self.position += 1;
                }
            } else if "(){}=+-*/%!<>,".chars().any(|symbol| symbol == character) {
                let pair = match (character, self.source.get(self.position + 1)) {
                    ('=', Some('=')) => Some("=="),
                    ('!', Some('=')) => Some("!="),
                    ('<', Some('=')) => Some("<="),
                    ('>', Some('=')) => Some(">="),
                    _ => None,
                };
                if let Some(pair) = pair {
                    tokens.push(Token::Symbol(pair.to_owned()));
                    self.position += 2;
                } else {
                    tokens.push(Token::Symbol(character.to_string()));
                    self.position += 1;
                }
            } else if character == '"' {
                self.position += 1;
                let start = self.position;
                while self.position < self.source.len() && self.source[self.position] != '"' {
                    self.position += 1;
                }
                if self.position == self.source.len() {
                    return Err(BloodError::new("unterminated string"));
                }
                let value: String = self.source[start..self.position].iter().collect();
                tokens.push(Token::String(value));
                self.position += 1;
            } else if character.is_ascii_digit() {
                let start = self.position;
                while self.position < self.source.len()
                    && self.source[self.position].is_ascii_digit()
                {
                    self.position += 1;
                }
                let value: String = self.source[start..self.position].iter().collect();
                let number = BigInt::parse_bytes(value.as_bytes(), 10)
                    .ok_or_else(|| BloodError::new("invalid number"))?;
                tokens.push(Token::Number(number));
            } else if character.is_alphabetic() || character == '_' {
                let start = self.position;
                while self.position < self.source.len()
                    && (self.source[self.position].is_alphanumeric()
                        || self.source[self.position] == '_')
                {
                    self.position += 1;
                }
                let name: String = self.source[start..self.position].iter().collect();
                tokens.push(Token::Ident(name));
            } else {
                return Err(BloodError::new(format!(
                    "unexpected character: {character}"
                )));
            }
        }
        tokens.push(Token::Eof);
        Ok(tokens)
    }
}

#[derive(Clone, Debug)]
enum Expr {
    Number(BigInt),
    String(String),
    Bool(bool),
    Variable(String),
    Binary {
        operator: String,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

#[derive(Clone, Debug)]
enum Statement {
    Let(String, Expr),
    Assign(String, Expr),
    Print(Expr),
    If {
        condition: Expr,
        body: Vec<Statement>,
        else_body: Option<Vec<Statement>>,
    },
    While {
        condition: Expr,
        body: Vec<Statement>,
    },
    Expr(Expr),
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    fn current(&self) -> &Token {
        &self.tokens[self.position]
    }

    fn advance(&mut self) -> Token {
        let token = std::mem::replace(&mut self.tokens[self.position], Token::Eof);
        self.position += 1;
        token
    }

    fn match_ident(&mut self, value: &str) -> bool {
        if matches!(self.current(), Token::Ident(name) if name == value) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn match_symbol(&mut self, value: &str) -> bool {
        if matches!(self.current(), Token::Symbol(symbol) if symbol == value) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect_symbol(&mut self, value: &str) -> Result<(), BloodError> {
        if self.match_symbol(value) {
            Ok(())
        } else {
            Err(BloodError::new(format!("expected {value}")))
        }
    }

    fn parse(&mut self) -> Result<Vec<Statement>, BloodError> {
        let mut statements = Vec::new();
        while !matches!(self.current(), Token::Eof) {
            statements.push(self.statement()?);
        }
        Ok(statements)
    }

    fn statement(&mut self) -> Result<Statement, BloodError> {
        if self.match_ident("let") {
            let name = match self.advance() {
                Token::Ident(name) => name,
                _ => return Err(BloodError::new("expected variable name")),
            };
            self.expect_symbol("=")?;
            return Ok(Statement::Let(name, self.expression()?));
        }
        if self.match_ident("print") {
            self.expect_symbol("(")?;
            let value = self.expression()?;
            self.expect_symbol(")")?;
            return Ok(Statement::Print(value));
        }
        if self.match_ident("if") {
            self.expect_symbol("(")?;
            let condition = self.expression()?;
            self.expect_symbol(")")?;
            let body = self.block()?;
            let else_body = if self.match_ident("else") {
                Some(self.block()?)
            } else {
                None
            };
            return Ok(Statement::If {
                condition,
                body,
                else_body,
            });
        }
        if self.match_ident("while") {
            self.expect_symbol("(")?;
            let condition = self.expression()?;
            self.expect_symbol(")")?;
            return Ok(Statement::While {
                condition,
                body: self.block()?,
            });
        }
        if let Token::Ident(name) = self.current() {
            let name = name.clone();
            self.advance();
            if self.match_symbol("=") {
                return Ok(Statement::Assign(name, self.expression()?));
            }
            return Ok(Statement::Expr(Expr::Variable(name)));
        }
        Err(BloodError::new("unknown statement"))
    }

    fn block(&mut self) -> Result<Vec<Statement>, BloodError> {
        self.expect_symbol("{")?;
        let mut statements = Vec::new();
        while !self.match_symbol("}") {
            if matches!(self.current(), Token::Eof) {
                return Err(BloodError::incomplete("expected }"));
            }
            statements.push(self.statement()?);
        }
        Ok(statements)
    }

    fn expression(&mut self) -> Result<Expr, BloodError> {
        self.comparison()
    }

    fn comparison(&mut self) -> Result<Expr, BloodError> {
        let mut left = self.addition()?;
        while let Token::Symbol(operator) = self.current() {
            if !["==", "!=", "<", ">", "<=", ">="].contains(&operator.as_str()) {
                break;
            }
            let operator = operator.clone();
            self.advance();
            left = Expr::Binary {
                operator,
                left: Box::new(left),
                right: Box::new(self.addition()?),
            };
        }
        Ok(left)
    }

    fn addition(&mut self) -> Result<Expr, BloodError> {
        let mut left = self.multiplication()?;
        while let Token::Symbol(operator) = self.current() {
            if operator != "+" && operator != "-" {
                break;
            }
            let operator = operator.clone();
            self.advance();
            left = Expr::Binary {
                operator,
                left: Box::new(left),
                right: Box::new(self.multiplication()?),
            };
        }
        Ok(left)
    }

    fn multiplication(&mut self) -> Result<Expr, BloodError> {
        let mut left = self.primary()?;
        while let Token::Symbol(operator) = self.current() {
            if operator != "*" && operator != "/" && operator != "%" {
                break;
            }
            let operator = operator.clone();
            self.advance();
            left = Expr::Binary {
                operator,
                left: Box::new(left),
                right: Box::new(self.primary()?),
            };
        }
        Ok(left)
    }

    fn primary(&mut self) -> Result<Expr, BloodError> {
        match self.advance() {
            Token::Number(number) => Ok(Expr::Number(number)),
            Token::String(value) => Ok(Expr::String(value)),
            Token::Ident(name) if name == "true" => Ok(Expr::Bool(true)),
            Token::Ident(name) if name == "false" => Ok(Expr::Bool(false)),
            Token::Ident(name) => Ok(Expr::Variable(name)),
            Token::Symbol(symbol) if symbol == "(" => {
                let expression = self.expression()?;
                self.expect_symbol(")")?;
                Ok(expression)
            }
            _ => Err(BloodError::new("expected a value")),
        }
    }
}

#[derive(Clone, Debug)]
enum Value {
    Number(BigInt),
    String(String),
    Bool(bool),
}

impl Value {
    fn as_integer(&self) -> Option<BigInt> {
        match self {
            Self::Number(value) => Some(value.clone()),
            Self::Bool(value) => Some(BigInt::from(u8::from(*value))),
            Self::String(_) => None,
        }
    }

    fn is_truthy(&self) -> bool {
        match self {
            Self::Number(value) => !value.is_zero(),
            Self::String(value) => !value.is_empty(),
            Self::Bool(value) => *value,
        }
    }

    fn as_printed(&self) -> String {
        match self {
            Self::Number(value) => value.to_string(),
            Self::String(value) => value.clone(),
            Self::Bool(true) => "True".to_string(),
            Self::Bool(false) => "False".to_string(),
        }
    }
}

#[derive(Default)]
pub struct Interpreter {
    variables: HashMap<String, Value>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn execute_source(
        &mut self,
        source: &str,
        output: &mut dyn Write,
    ) -> Result<(), BloodError> {
        let tokens = Lexer::new(source).tokenize()?;
        let statements = Parser::new(tokens).parse()?;
        self.execute(&statements, output)
    }

    fn execute(
        &mut self,
        statements: &[Statement],
        output: &mut dyn Write,
    ) -> Result<(), BloodError> {
        for statement in statements {
            self.execute_statement(statement, output)?;
        }
        Ok(())
    }

    fn execute_statement(
        &mut self,
        statement: &Statement,
        output: &mut dyn Write,
    ) -> Result<(), BloodError> {
        match statement {
            Statement::Let(name, expression) => {
                self.variables
                    .insert(name.clone(), self.evaluate(expression)?);
            }
            Statement::Assign(name, expression) => {
                if !self.variables.contains_key(name) {
                    return Err(BloodError::new(format!("undefined variable: {name}")));
                }
                let value = self.evaluate(expression)?;
                self.variables.insert(name.clone(), value);
            }
            Statement::Print(expression) => {
                writeln!(output, "{}", self.evaluate(expression)?.as_printed())?;
            }
            Statement::If {
                condition,
                body,
                else_body,
            } => {
                if self.evaluate(condition)?.is_truthy() {
                    self.execute(body, output)?;
                } else if let Some(else_body) = else_body {
                    self.execute(else_body, output)?;
                }
            }
            Statement::While { condition, body } => {
                while self.evaluate(condition)?.is_truthy() {
                    self.execute(body, output)?;
                }
            }
            Statement::Expr(expression) => {
                self.evaluate(expression)?;
            }
        }
        Ok(())
    }

    fn evaluate(&self, expression: &Expr) -> Result<Value, BloodError> {
        match expression {
            Expr::Number(value) => Ok(Value::Number(value.clone())),
            Expr::String(value) => Ok(Value::String(value.clone())),
            Expr::Bool(value) => Ok(Value::Bool(*value)),
            Expr::Variable(name) => self
                .variables
                .get(name)
                .cloned()
                .ok_or_else(|| BloodError::new(format!("undefined variable: {name}"))),
            Expr::Binary {
                operator,
                left,
                right,
            } => {
                let left = self.evaluate(left)?;
                let right = self.evaluate(right)?;
                apply_binary(operator, left, right)
            }
        }
    }
}

fn apply_binary(operator: &str, left: Value, right: Value) -> Result<Value, BloodError> {
    if operator == "==" || operator == "!=" {
        let equal = match (left.as_integer(), right.as_integer()) {
            (Some(left), Some(right)) => left == right,
            _ => {
                matches!((&left, &right), (Value::String(left), Value::String(right)) if left == right)
            }
        };
        return Ok(Value::Bool(if operator == "==" { equal } else { !equal }));
    }

    if operator == "+"
        && let (Value::String(left), Value::String(right)) = (&left, &right)
    {
        return Ok(Value::String(format!("{left}{right}")));
    }

    if ["<", ">", "<=", ">="].contains(&operator) {
        let ordering = match (left.as_integer(), right.as_integer()) {
            (Some(left), Some(right)) => left.cmp(&right),
            _ => match (&left, &right) {
                (Value::String(left), Value::String(right)) => left.cmp(right),
                _ => return Err(invalid_operation(operator)),
            },
        };
        let result = match operator {
            "<" => ordering.is_lt(),
            ">" => ordering.is_gt(),
            "<=" => !ordering.is_gt(),
            ">=" => !ordering.is_lt(),
            _ => unreachable!(),
        };
        return Ok(Value::Bool(result));
    }

    let (left, right) = match (left.as_integer(), right.as_integer()) {
        (Some(left), Some(right)) => (left, right),
        _ => return Err(invalid_operation(operator)),
    };
    if (operator == "/" || operator == "%") && right.is_zero() {
        return Err(BloodError::new("division by zero"));
    }
    match operator {
        "+" => Ok(Value::Number(left + right)),
        "-" => Ok(Value::Number(left - right)),
        "*" => Ok(Value::Number(left * right)),
        "/" | "%" => {
            let mut quotient = &left / &right;
            let remainder = &left % &right;
            if !remainder.is_zero()
                && ((left.sign() == Sign::Minus) != (right.sign() == Sign::Minus))
            {
                quotient -= 1;
            }
            if operator == "/" {
                Ok(Value::Number(quotient))
            } else {
                Ok(Value::Number(left - quotient * right))
            }
        }
        _ => Err(invalid_operation(operator)),
    }
}

fn invalid_operation(operator: &str) -> BloodError {
    BloodError::new(format!("invalid operation: {operator}"))
}

#[cfg(test)]
mod tests {
    use super::{BloodError, Interpreter};

    fn run(source: &str) -> Result<String, BloodError> {
        let mut output = Vec::new();
        Interpreter::new().execute_source(source, &mut output)?;
        Ok(String::from_utf8(output).expect("interpreter output is valid UTF-8"))
    }

    #[test]
    fn runs_example_program() {
        assert_eq!(
            run(include_str!("../../../example.rakt")).unwrap(),
            "5\n4\n3\n2\n1\nDone\n"
        );
    }

    #[test]
    fn handles_assignment_and_comparisons() {
        assert_eq!(
            run("let x = 2\nx = x * 3\nif (x >= 6) { print(x) }").unwrap(),
            "6\n"
        );
    }

    #[test]
    fn preserves_floor_division_and_modulo_for_negative_integers() {
        assert_eq!(
            run("let x = 0 - 5\nprint(x / 2)\nprint(x % 2)").unwrap(),
            "-3\n1\n"
        );
    }

    #[test]
    fn supports_arbitrary_precision_integers() {
        assert_eq!(
            run("print(123456789012345678901234567890)").unwrap(),
            "123456789012345678901234567890\n"
        );
    }

    #[test]
    fn reports_undefined_variables() {
        assert_eq!(
            run("print(missing)").unwrap_err().to_string(),
            "undefined variable: missing"
        );
    }

    #[test]
    fn reports_unterminated_strings() {
        assert_eq!(
            run("print(\"oops)").unwrap_err().to_string(),
            "unterminated string"
        );
    }

    #[test]
    fn reports_incomplete_blocks_for_the_repl() {
        let error = run("if (true) {").unwrap_err();
        assert_eq!(error.to_string(), "expected }");
        assert!(error.is_incomplete());
    }
}
