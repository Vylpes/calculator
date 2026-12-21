use std::fmt;

#[derive(Debug, Clone)]
pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug)]
pub enum CalculatorError {
    DivisionByZero,
    InvalidExpression,
    InvalidNumber(String),
    UnclosedBracket,
    UnmatchedClosingBracket,
}

impl fmt::Display for CalculatorError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CalculatorError::DivisionByZero => write!(f, "Error: Division by zero"),
            CalculatorError::InvalidExpression => write!(f, "Error: Invalid expression"),
            CalculatorError::InvalidNumber(s) => write!(f, "Error: Invalid number '{}'", s),
            CalculatorError::UnclosedBracket => {
                write!(f, "Error: Unclosed bracket, missing ')'")
            }
            CalculatorError::UnmatchedClosingBracket => {
                write!(f, "Error: Unmatched closing bracket ')'")
            }
        }
    }
}

impl Operation {
    fn from_char(ch: char) -> Option<Operation> {
        match ch {
            '+' => Some(Operation::Add),
            '-' => Some(Operation::Subtract),
            '*' => Some(Operation::Multiply),
            '/' => Some(Operation::Divide),
            _ => None,
        }
    }
}

pub struct Calculator;

impl Calculator {
    pub fn new() -> Self {
        Calculator
    }

    pub fn evaluate(&self, expression: &str) -> Result<f64, CalculatorError> {
        // Ignore whitespace so "2+3", "2 + 3", and "( 2 + 3 )" all parse the same.
        let chars: Vec<char> = expression.chars().filter(|c| !c.is_whitespace()).collect();

        if chars.is_empty() {
            return Err(CalculatorError::InvalidExpression);
        }

        // Report bracket mistakes before anything else so the user gets a clear message.
        Self::check_brackets(&chars)?;

        let has_operator = chars
            .iter()
            .skip(1)
            .any(|ch| Operation::from_char(*ch).is_some());
        let has_brackets = chars.contains(&'(');

        // A lone number (e.g. "5") is not an expression; a bracketed group like "(2 + 3)" is.
        if !has_operator && !has_brackets {
            return Err(CalculatorError::InvalidExpression);
        }

        let mut i = 0;
        let result = match self.parse_expression(&chars, &mut i) {
            Ok(n) => n,
            // No operator at all (e.g. "invalid") → InvalidExpression; otherwise InvalidNumber
            Err(CalculatorError::InvalidNumber(_)) if !has_operator => {
                return Err(CalculatorError::InvalidExpression);
            }
            Err(e) => return Err(e),
        };

        if i < chars.len() {
            return Err(CalculatorError::InvalidExpression);
        }

        Ok(result)
    }

    /// Check that every `(` has a matching `)` and no `)` appears without an open `(`.
    fn check_brackets(chars: &[char]) -> Result<(), CalculatorError> {
        let mut depth: usize = 0;
        for ch in chars {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth = depth
                        .checked_sub(1)
                        .ok_or(CalculatorError::UnmatchedClosingBracket)?;
                }
                _ => {}
            }
        }

        if depth > 0 {
            return Err(CalculatorError::UnclosedBracket);
        }
        Ok(())
    }

    /// Parse "operand operator operand [operator operand]..." starting at `i`,
    /// evaluating left to right. Stops at the end of input or at a `)`, which
    /// the caller (a bracketed operand) consumes.
    fn parse_expression(&self, chars: &[char], i: &mut usize) -> Result<f64, CalculatorError> {
        let mut result = self.parse_operand(chars, i)?;

        while *i < chars.len() && chars[*i] != ')' {
            let operation =
                Operation::from_char(chars[*i]).ok_or(CalculatorError::InvalidExpression)?;
            *i += 1;

            let right = self.parse_operand(chars, i)?;
            result = self.calculate(result, right, operation)?;
        }

        Ok(result)
    }

    /// Parse a number or a bracketed sub-expression starting at `i`.
    /// A bracketed group is fully evaluated before it is used by the surrounding operation.
    fn parse_operand(&self, chars: &[char], i: &mut usize) -> Result<f64, CalculatorError> {
        if chars.get(*i) != Some(&'(') {
            return Self::parse_number(chars, i);
        }

        *i += 1;
        let value = self.parse_expression(chars, i)?;

        if chars.get(*i) != Some(&')') {
            return Err(CalculatorError::UnclosedBracket);
        }
        *i += 1;

        Ok(value)
    }

    /// Parse a number starting at `i`, advancing `i` past the number.
    /// Allows an optional leading `-` (unary minus / negative number).
    fn parse_number(chars: &[char], i: &mut usize) -> Result<f64, CalculatorError> {
        let start = *i;

        if *i < chars.len() && chars[*i] == '-' {
            *i += 1;
        }

        let num_start = *i;
        while *i < chars.len() && (chars[*i].is_ascii_digit() || chars[*i] == '.') {
            *i += 1;
        }

        if *i == num_start {
            // No digits after optional sign — not a valid number
            // Missing operand: end of input, another operator, or a bracket.
            match chars.get(start) {
                None | Some('(') | Some(')') => return Err(CalculatorError::InvalidExpression),
                Some(&ch) if Operation::from_char(ch).is_some() => {
                    return Err(CalculatorError::InvalidExpression);
                }
                Some(&ch) => return Err(CalculatorError::InvalidNumber(ch.to_string())),
            }
        }

        let number_str: String = chars[start..*i].iter().collect();
        number_str
            .parse::<f64>()
            .map_err(|_| CalculatorError::InvalidNumber(number_str))
    }

    pub fn calculate(&self, left: f64, right: f64, operation: Operation) -> Result<f64, CalculatorError> {
        match operation {
            Operation::Add => Ok(left + right),
            Operation::Subtract => Ok(left - right),
            Operation::Multiply => Ok(left * right),
            Operation::Divide => {
                if right == 0.0 {
                    Err(CalculatorError::DivisionByZero)
                } else {
                    Ok(left / right)
                }
            }
        }
    }
}
