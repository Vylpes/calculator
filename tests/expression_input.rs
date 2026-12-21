use vyxcalc::calculator::{Calculator, CalculatorError};
use vyxcalc::expression_input::ExpressionInput;

/// Feed a sequence of GUI key presses into a fresh input.
fn type_keys(input: &mut ExpressionInput, keys: &str) {
    for ch in keys.chars() {
        match ch {
            '0'..='9' => input.push_digit(ch),
            '.' => input.push_decimal(),
            '+' | '-' | '*' | '/' => input.push_operator(ch),
            '(' => input.open_bracket(),
            ')' => input.close_bracket(),
            _ => panic!("unexpected key {ch}"),
        }
    }
}

fn eval_keys(keys: &str) -> Option<Result<String, CalculatorError>> {
    let mut input = ExpressionInput::new();
    type_keys(&mut input, keys);
    input.evaluate(&Calculator::new())
}

#[test]
fn test_gui_brackets_match_cli() {
    let calc = Calculator::new();
    for expr in ["(2+3)*4", "2+(3*4)", "((2+3)*2)-1", "2+3*4"] {
        let gui = eval_keys(expr).unwrap().unwrap();
        let cli = calc.evaluate(expr).unwrap();
        assert_eq!(gui, cli.to_string(), "{expr}");
    }
    assert_eq!(eval_keys("(2+3)*4").unwrap().unwrap(), "20");
    assert_eq!(eval_keys("2+(3*4)").unwrap().unwrap(), "14");
    assert_eq!(eval_keys("((2+3)*2)-1").unwrap().unwrap(), "9");
}

#[test]
fn test_gui_unclosed_bracket_is_error() {
    assert!(matches!(
        eval_keys("(2+3"),
        Some(Err(CalculatorError::UnclosedBracket))
    ));
    assert!(matches!(
        eval_keys("2+3)"),
        Some(Err(CalculatorError::UnmatchedClosingBracket))
    ));
}

#[test]
fn test_gui_error_clears_input() {
    let mut input = ExpressionInput::new();
    type_keys(&mut input, "(2+3");
    assert!(input.evaluate(&Calculator::new()).unwrap().is_err());
    assert_eq!(input.display(), "0");
}

#[test]
fn test_gui_display_shows_expression() {
    let mut input = ExpressionInput::new();
    assert_eq!(input.display(), "0");
    type_keys(&mut input, "(2+3)*4");
    assert_eq!(input.display(), "(2+3)*4");
}

#[test]
fn test_gui_consecutive_operators_replace() {
    let mut input = ExpressionInput::new();
    type_keys(&mut input, "5+*2");
    assert_eq!(input.expression(), "5*2");
}

#[test]
fn test_gui_operator_on_empty_starts_from_zero() {
    let mut input = ExpressionInput::new();
    type_keys(&mut input, "+3");
    assert_eq!(input.expression(), "0+3");
}

#[test]
fn test_gui_minus_after_open_bracket_is_negative() {
    let mut input = ExpressionInput::new();
    type_keys(&mut input, "(-2+5)*2");
    assert_eq!(input.expression(), "(-2+5)*2");
    assert_eq!(input.evaluate(&Calculator::new()).unwrap().unwrap(), "6");

    let mut input = ExpressionInput::new();
    type_keys(&mut input, "(*");
    assert_eq!(input.expression(), "(");
}

#[test]
fn test_gui_decimal_handling() {
    let mut input = ExpressionInput::new();
    type_keys(&mut input, ".5+1..5");
    assert_eq!(input.expression(), "0.5+1.5");
}

#[test]
fn test_gui_result_can_be_continued_or_replaced() {
    let calc = Calculator::new();

    let mut input = ExpressionInput::new();
    type_keys(&mut input, "(2+3)*4");
    assert_eq!(input.evaluate(&calc).unwrap().unwrap(), "20");
    type_keys(&mut input, "+1");
    assert_eq!(input.expression(), "20+1");

    let mut input = ExpressionInput::new();
    type_keys(&mut input, "2+3");
    input.evaluate(&calc);
    type_keys(&mut input, "7");
    assert_eq!(input.expression(), "7");
}

#[test]
fn test_gui_equals_without_operation_does_nothing() {
    let calc = Calculator::new();

    let mut input = ExpressionInput::new();
    assert!(input.evaluate(&calc).is_none());

    type_keys(&mut input, "5");
    assert!(input.evaluate(&calc).is_none());
    assert_eq!(input.display(), "5");

    type_keys(&mut input, "+1");
    assert_eq!(input.evaluate(&calc).unwrap().unwrap(), "6");
    // Pressing = again keeps the result rather than erroring.
    assert!(input.evaluate(&calc).is_none());
    assert_eq!(input.display(), "6");
}

#[test]
fn test_gui_backspace_and_clear() {
    let mut input = ExpressionInput::new();
    type_keys(&mut input, "(2+3)");
    input.backspace();
    assert_eq!(input.expression(), "(2+3");
    input.clear();
    assert_eq!(input.display(), "0");
}
