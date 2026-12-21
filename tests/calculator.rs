use vyxcalc::calculator::{Calculator, CalculatorError};
use vyxcalc::session_history::SessionHistory;

#[test]
fn test_basic_arithmetic() {
    let calc = Calculator::new();
    
    assert_eq!(calc.evaluate("2 + 3").unwrap(), 5.0);
    assert_eq!(calc.evaluate("10 - 4").unwrap(), 6.0);
    assert_eq!(calc.evaluate("3 * 7").unwrap(), 21.0);
    assert_eq!(calc.evaluate("15 / 3").unwrap(), 5.0);
}

#[test]
fn test_multiple_operations_left_to_right() {
    let calc = Calculator::new();

    // Left-to-right: (5 + 2) * 6 = 42, not BIDMAS 17
    assert_eq!(calc.evaluate("5 + 2 * 6").unwrap(), 42.0);
    // (8 / 2) + 3 = 7
    assert_eq!(calc.evaluate("8 / 2 + 3").unwrap(), 7.0);
    // (20 - 10) / 2 = 5
    assert_eq!(calc.evaluate("20 - 10 / 2").unwrap(), 5.0);
    // (1 + 2 + 3) * 4 = 24
    assert_eq!(calc.evaluate("1 + 2 + 3 * 4").unwrap(), 24.0);
}

#[test]
fn test_multiple_operations_with_extra_whitespace() {
    let calc = Calculator::new();
    assert_eq!(calc.evaluate("  5  +  2  *  6  ").unwrap(), 42.0);
}

#[test]
fn test_expressions_without_spaces() {
    let calc = Calculator::new();

    assert_eq!(calc.evaluate("2+3").unwrap(), 5.0);
    assert_eq!(calc.evaluate("10-4").unwrap(), 6.0);
    assert_eq!(calc.evaluate("3*7").unwrap(), 21.0);
    assert_eq!(calc.evaluate("15/3").unwrap(), 5.0);
}

#[test]
fn test_expressions_ignore_extra_whitespace() {
    let calc = Calculator::new();

    assert_eq!(calc.evaluate("2  +  3").unwrap(), 5.0);
    assert_eq!(calc.evaluate("\t10\t-\t4\t").unwrap(), 6.0);
}

#[test]
fn test_division_by_zero() {
    let calc = Calculator::new();
    assert!(matches!(calc.evaluate("5 / 0"), Err(CalculatorError::DivisionByZero)));
    assert!(matches!(calc.evaluate("5/0"), Err(CalculatorError::DivisionByZero)));
}

#[test]
fn test_division_by_zero_in_chain() {
    let calc = Calculator::new();
    assert!(matches!(
        calc.evaluate("5 / 0 * 6"),
        Err(CalculatorError::DivisionByZero)
    ));
}

#[test]
fn test_invalid_expression() {
    let calc = Calculator::new();
    assert!(matches!(calc.evaluate("2 +"), Err(CalculatorError::InvalidExpression)));
    assert!(matches!(calc.evaluate("2+"), Err(CalculatorError::InvalidExpression)));
    assert!(matches!(calc.evaluate("invalid"), Err(CalculatorError::InvalidExpression)));
    assert!(matches!(calc.evaluate("5 + 2 *"), Err(CalculatorError::InvalidExpression)));
    assert!(matches!(calc.evaluate("5 + * 6"), Err(CalculatorError::InvalidExpression)));
}

#[test]
fn test_invalid_numbers() {
    let calc = Calculator::new();
    assert!(matches!(calc.evaluate("abc + 3"), Err(CalculatorError::InvalidNumber(_))));
    assert!(matches!(calc.evaluate("abc+3"), Err(CalculatorError::InvalidNumber(_))));
}

#[test]
fn test_session_history_cycles_backward_and_forward() {
    let mut history = SessionHistory::new();
    history.save("2 + 3");
    history.save("10 - 4");

    assert_eq!(history.previous(), Some("10 - 4"));
    assert_eq!(history.previous(), Some("2 + 3"));
    assert_eq!(history.next(), Some("10 - 4"));
    assert_eq!(history.next(), Some(""));
}

#[test]
fn test_session_history_skips_empty_submissions() {
    let mut history = SessionHistory::new();
    history.save("2 + 3");
    assert!(!history.save(""));
    assert!(!history.save("   "));
    history.save("4 + 5");

    assert_eq!(history.previous(), Some("4 + 5"));
    assert_eq!(history.previous(), Some("2 + 3"));
}

#[test]
fn test_session_history_keeps_invalid_expressions() {
    let mut history = SessionHistory::new();
    history.save("2 +");
    history.save("3 + 3");

    assert_eq!(history.previous(), Some("3 + 3"));
    assert_eq!(history.previous(), Some("2 +"));
}

#[test]
fn test_session_history_is_session_scoped() {
    let mut first = SessionHistory::new();
    first.save("7 - 1");

    let mut second = SessionHistory::new();
    assert!(second.is_empty());
    assert_eq!(second.previous(), None);
}
#[test]
fn test_brackets_evaluated_first() {
    let calc = Calculator::new();

    assert_eq!(calc.evaluate("(2 + 3) * 4").unwrap(), 20.0);
    assert_eq!(calc.evaluate("2 + (3 * 4)").unwrap(), 14.0);
    // Without brackets this would be (10 - 2) * 3 = 24 left to right
    assert_eq!(calc.evaluate("10 - (2 * 3)").unwrap(), 4.0);
    assert_eq!(calc.evaluate("(2 + 3)").unwrap(), 5.0);
    assert_eq!(calc.evaluate("(2 + 3) * (1 + 1)").unwrap(), 10.0);
}

#[test]
fn test_nested_brackets() {
    let calc = Calculator::new();

    assert_eq!(calc.evaluate("((2 + 3) * 2) - 1").unwrap(), 9.0);
    assert_eq!(calc.evaluate("2 * (3 + (4 - 1))").unwrap(), 12.0);
    assert_eq!(calc.evaluate("(((1 + 1)))").unwrap(), 2.0);
}

#[test]
fn test_brackets_ignore_whitespace() {
    let calc = Calculator::new();

    assert_eq!(calc.evaluate("( 2 + 3 ) * 4").unwrap(), 20.0);
    assert_eq!(calc.evaluate("(2+3)*4").unwrap(), 20.0);
}

#[test]
fn test_brackets_with_negative_numbers() {
    let calc = Calculator::new();

    assert_eq!(calc.evaluate("(-2 + 5) * 2").unwrap(), 6.0);
    assert_eq!(calc.evaluate("3 * (-2)").unwrap(), -6.0);
}

#[test]
fn test_unclosed_brackets() {
    let calc = Calculator::new();

    assert!(matches!(
        calc.evaluate("(2 + 3"),
        Err(CalculatorError::UnclosedBracket)
    ));
    assert!(matches!(
        calc.evaluate("((2 + 3)"),
        Err(CalculatorError::UnclosedBracket)
    ));
    assert!(matches!(
        calc.evaluate("(2 + 3) * (4"),
        Err(CalculatorError::UnclosedBracket)
    ));
}

#[test]
fn test_unmatched_closing_brackets() {
    let calc = Calculator::new();

    assert!(matches!(
        calc.evaluate("2 + 3)"),
        Err(CalculatorError::UnmatchedClosingBracket)
    ));
    assert!(matches!(
        calc.evaluate("(2 + 3))"),
        Err(CalculatorError::UnmatchedClosingBracket)
    ));
    assert!(matches!(
        calc.evaluate(")2 + 3("),
        Err(CalculatorError::UnmatchedClosingBracket)
    ));
}

#[test]
fn test_bracket_error_messages() {
    assert_eq!(
        CalculatorError::UnclosedBracket.to_string(),
        "Error: Unclosed bracket, missing ')'"
    );
    assert_eq!(
        CalculatorError::UnmatchedClosingBracket.to_string(),
        "Error: Unmatched closing bracket ')'"
    );
}

#[test]
fn test_invalid_bracket_contents() {
    let calc = Calculator::new();

    assert!(matches!(
        calc.evaluate("()"),
        Err(CalculatorError::InvalidExpression)
    ));
    assert!(matches!(
        calc.evaluate("(2 +) * 3"),
        Err(CalculatorError::InvalidExpression)
    ));
    assert!(matches!(
        calc.evaluate("2 (3 + 4)"),
        Err(CalculatorError::InvalidExpression)
    ));
    assert!(matches!(
        calc.evaluate("(2 + 3) 4"),
        Err(CalculatorError::InvalidExpression)
    ));
    assert!(matches!(
        calc.evaluate("(1 / 0) + 2"),
        Err(CalculatorError::DivisionByZero)
    ));
}

#[test]
fn test_single_number_is_still_invalid() {
    let calc = Calculator::new();
    assert!(matches!(
        calc.evaluate("5"),
        Err(CalculatorError::InvalidExpression)
    ));
}
