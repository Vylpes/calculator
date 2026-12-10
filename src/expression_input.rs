use crate::calculator::{Calculator, CalculatorError};

/// Builds an expression from GUI key/button presses so the GUI can evaluate
/// whole expressions (including brackets) with the same engine as the CLI.
#[derive(Debug, Default)]
pub struct ExpressionInput {
    expression: String,
    /// True right after `=`: the expression holds the last result.
    showing_result: bool,
}

fn is_operator(ch: char) -> bool {
    matches!(ch, '+' | '-' | '*' | '/')
}

/// Format a result without a trailing `.0` for whole numbers.
pub fn format_result(result: f64) -> String {
    if result.fract() == 0.0 {
        format!("{}", result as i64)
    } else {
        format!("{}", result)
    }
}

impl ExpressionInput {
    pub fn new() -> Self {
        Self::default()
    }

    /// The raw expression built so far.
    pub fn expression(&self) -> &str {
        &self.expression
    }

    /// Text to show on the display.
    pub fn display(&self) -> String {
        if self.expression.is_empty() {
            "0".to_string()
        } else {
            self.expression.clone()
        }
    }

    /// Starting a new number or group after `=` replaces the previous result.
    fn start_fresh_if_showing_result(&mut self) {
        if self.showing_result {
            self.expression.clear();
            self.showing_result = false;
        }
    }

    pub fn push_digit(&mut self, digit: char) {
        self.start_fresh_if_showing_result();
        self.expression.push(digit);
    }

    pub fn push_decimal(&mut self) {
        self.start_fresh_if_showing_result();

        let current_number: String = self
            .expression
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();

        if current_number.contains('.') {
            return;
        }
        if current_number.is_empty() {
            self.expression.push('0');
        }
        self.expression.push('.');
    }

    /// Append an operator. Pressing operators back to back replaces the
    /// previous one; a `-` straight after `(` starts a negative number.
    pub fn push_operator(&mut self, op: char) {
        debug_assert!(is_operator(op));
        // An operator after `=` continues from the result.
        self.showing_result = false;

        if self.expression.ends_with(is_operator) {
            self.expression.pop();
        }

        match self.expression.chars().last() {
            None => {
                // Same as the old behaviour: an operator on an empty display applies to 0.
                self.expression.push('0');
                self.expression.push(op);
            }
            Some('(') if op != '-' => {}
            Some(_) => self.expression.push(op),
        }
    }

    pub fn open_bracket(&mut self) {
        self.start_fresh_if_showing_result();
        self.expression.push('(');
    }

    pub fn close_bracket(&mut self) {
        self.showing_result = false;
        self.expression.push(')');
    }

    pub fn backspace(&mut self) {
        self.showing_result = false;
        self.expression.pop();
    }

    pub fn clear(&mut self) {
        self.expression.clear();
        self.showing_result = false;
    }

    /// Evaluate the expression. On success the result replaces the expression
    /// so further operators continue from it; on error the input is cleared.
    /// Returns `None` when there is nothing to evaluate (empty input, a lone
    /// number, or `=` pressed again on a result), matching the old GUI.
    pub fn evaluate(&mut self, calculator: &Calculator) -> Option<Result<String, CalculatorError>> {
        if self.expression.is_empty()
            || self.showing_result
            || self.expression.parse::<f64>().is_ok()
        {
            return None;
        }

        let outcome = calculator.evaluate(&self.expression).map(format_result);
        match &outcome {
            Ok(result) => self.expression = result.clone(),
            Err(_) => self.expression.clear(),
        }
        self.showing_result = true;
        Some(outcome)
    }
}
