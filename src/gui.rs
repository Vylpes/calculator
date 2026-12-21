use gtk4::prelude::*;
use gtk4::{
    glib, Application, ApplicationWindow, Box, Button, CssProvider, Entry, Grid, IconTheme,
    Orientation, Window,
};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use crate::calculator::Calculator;
use crate::expression_input::ExpressionInput;

const APP_ID: &str = "com.vylpes.vyxcalc";
const ICON_NAME: &str = "com.vylpes.vyxcalc";
const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

const STYLE: &str = r#"
window {
    background-color: #F5F5F5;
}

.calc-root {
    background-color: #F5F5F5;
}

.calc-display {
    background-color: #FFFFFF;
    color: #444444;
    border: none;
    border-radius: 12px;
    padding: 18px 16px;
    font-size: 28px;
    font-weight: 500;
    box-shadow: inset 0 2px 5px rgba(0, 0, 0, 0.08);
    min-height: 28px;
}

.calc-display:focus {
    box-shadow: inset 0 2px 5px rgba(0, 0, 0, 0.08);
    outline: none;
    border: none;
}

.calc-btn {
    background: #FFFFFF;
    color: #444444;
    border: none;
    border-radius: 12px;
    font-size: 20px;
    font-weight: 500;
    min-width: 56px;
    min-height: 52px;
    padding: 8px;
    box-shadow: 0 2px 6px rgba(0, 0, 0, 0.10);
    transition: 100ms ease-in-out;
}

.calc-btn:hover {
    background: #FAFAFA;
}

.calc-btn:active {
    box-shadow: inset 0 2px 4px rgba(0, 0, 0, 0.10);
}

.calc-btn-clear {
    color: #FF9800;
    border: 1px solid rgba(255, 152, 0, 0.35);
}

.calc-btn-equals-primary {
    background-image: linear-gradient(to bottom, #FFC133, #FF9800);
    color: #FFFFFF;
    font-weight: 600;
    box-shadow: 0 2px 6px rgba(255, 152, 0, 0.35);
}

.calc-btn-equals-primary:hover {
    background-image: linear-gradient(to bottom, #FFCA4D, #FFA31A);
}

.calc-btn-equals-primary:active {
    background-image: linear-gradient(to bottom, #FF9800, #F57C00);
    box-shadow: inset 0 2px 4px rgba(0, 0, 0, 0.15);
}
"#;

pub fn run_gui_mode() -> glib::ExitCode {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    // Clap already consumed argv (e.g. "gui"). Passing those through to
    // GApplication makes it treat leftover args as files to open and fail with
    // "This application can not open files". Only forward the program name.
    let program = std::env::args().next().unwrap_or_else(|| "calculator-app".to_string());
    app.run_with_args(&[program])
}

fn load_css() {
    let provider = CssProvider::new();
    provider.load_from_data(STYLE);
    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

fn cache_dir() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME") {
        return PathBuf::from(xdg);
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".cache");
    }
    std::env::temp_dir()
}

/// GTK4 windows use icon-name (looked up in the icon theme). Embed the PNG in
/// the binary and expose it via a local hicolor search path.
fn setup_window_icon(window: &ApplicationWindow) {
    let Some(display) = gtk4::gdk::Display::default() else {
        return;
    };

    let icon_root = cache_dir().join("vyxcalc/icons");
    let apps_dir = icon_root.join("hicolor/128x128/apps");
    if std::fs::create_dir_all(&apps_dir).is_err() {
        return;
    }

    let icon_path = apps_dir.join(format!("{ICON_NAME}.png"));
    if std::fs::write(&icon_path, ICON_PNG).is_err() {
        return;
    }

    let theme = IconTheme::for_display(&display);
    theme.add_search_path(&icon_root);
    Window::set_default_icon_name(ICON_NAME);
    window.set_icon_name(Some(ICON_NAME));
}

fn styled_button(label: &str, classes: &[&str]) -> Button {
    let button = Button::with_label(label);
    button.add_css_class("calc-btn");
    for class in classes {
        button.add_css_class(class);
    }
    button.set_hexpand(true);
    button.set_vexpand(true);
    button
}

fn build_ui(app: &Application) {
    load_css();

    let calculator = Rc::new(Calculator::new());
    // The GUI builds a full expression and evaluates it with the same engine as the CLI,
    // so brackets and multi-operation chains behave identically in both modes.
    let input = Rc::new(RefCell::new(ExpressionInput::new()));

    // Size to content — avoid leftover empty space under the keypad
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Calculator")
        .default_width(300)
        .resizable(false)
        .build();
    setup_window_icon(&window);

    let vbox = Box::new(Orientation::Vertical, 12);
    vbox.add_css_class("calc-root");
    vbox.set_margin_top(16);
    vbox.set_margin_bottom(16);
    vbox.set_margin_start(16);
    vbox.set_margin_end(16);

    let display = Entry::new();
    display.set_text("0");
    display.set_editable(false);
    display.set_can_focus(false);
    display.add_css_class("calc-display");
    gtk4::prelude::EditableExt::set_alignment(&display, 1.0);
    vbox.append(&display);

    // Grid layout:
    // (----- )-----  (brackets double-wide)
    // C  /  *  -
    // 7  8  9  +
    // 4  5  6  +  (+ is double-tall)
    // 1  2  3  =
    // 0----- .  =  (0 double-wide, = double-tall)
    let grid = Grid::new();
    grid.set_row_spacing(10);
    grid.set_column_spacing(10);
    grid.set_row_homogeneous(true);
    grid.set_column_homogeneous(true);

    let open_bracket_btn = styled_button("(", &[]);
    let close_bracket_btn = styled_button(")", &[]);
    let clear_btn = styled_button("C", &["calc-btn-clear"]);
    let divide_btn = styled_button("/", &[]);
    let multiply_btn = styled_button("*", &[]);
    let subtract_btn = styled_button("-", &[]);
    let btn7 = styled_button("7", &[]);
    let btn8 = styled_button("8", &[]);
    let btn9 = styled_button("9", &[]);
    let add_btn = styled_button("+", &[]);
    let btn4 = styled_button("4", &[]);
    let btn5 = styled_button("5", &[]);
    let btn6 = styled_button("6", &[]);
    let btn1 = styled_button("1", &[]);
    let btn2 = styled_button("2", &[]);
    let btn3 = styled_button("3", &[]);
    let btn0 = styled_button("0", &[]);
    let dot_btn = styled_button(".", &[]);
    let equals_btn = styled_button("=", &["calc-btn-equals-primary"]);

    // attach(child, column, row, width, height)
    grid.attach(&open_bracket_btn, 0, 0, 2, 1);
    grid.attach(&close_bracket_btn, 2, 0, 2, 1);

    grid.attach(&clear_btn, 0, 1, 1, 1);
    grid.attach(&divide_btn, 1, 1, 1, 1);
    grid.attach(&multiply_btn, 2, 1, 1, 1);
    grid.attach(&subtract_btn, 3, 1, 1, 1);

    grid.attach(&btn7, 0, 2, 1, 1);
    grid.attach(&btn8, 1, 2, 1, 1);
    grid.attach(&btn9, 2, 2, 1, 1);
    grid.attach(&add_btn, 3, 2, 1, 2); // + double-tall

    grid.attach(&btn4, 0, 3, 1, 1);
    grid.attach(&btn5, 1, 3, 1, 1);
    grid.attach(&btn6, 2, 3, 1, 1);

    grid.attach(&btn1, 0, 4, 1, 1);
    grid.attach(&btn2, 1, 4, 1, 1);
    grid.attach(&btn3, 2, 4, 1, 1);
    grid.attach(&equals_btn, 3, 4, 1, 2); // = double-tall

    grid.attach(&btn0, 0, 5, 2, 1); // 0 double-wide
    grid.attach(&dot_btn, 2, 5, 1, 1);

    vbox.append(&grid);
    window.set_child(Some(&vbox));

    // Redraw the display from the current expression.
    let refresh = {
        let display = display.clone();
        let input = input.clone();
        Rc::new(move || {
            display.set_text(&input.borrow().display());
            display.set_tooltip_text(None);
        })
    };

    // Run an edit on the expression, then redraw.
    let edit = {
        let input = input.clone();
        let refresh = refresh.clone();
        Rc::new(move |f: &dyn Fn(&mut ExpressionInput)| {
            f(&mut input.borrow_mut());
            refresh();
        })
    };

    let evaluate = {
        let display = display.clone();
        let input = input.clone();
        let calculator = calculator.clone();
        Rc::new(move || {
            // Bind the result first so the RefCell borrow ends before the match.
            let outcome = input.borrow_mut().evaluate(&calculator);
            match outcome {
                Some(Ok(result)) => {
                    display.set_text(&result);
                    display.set_tooltip_text(None);
                }
                Some(Err(e)) => {
                    // Keep the display short; the full message is in the tooltip.
                    display.set_text("Error");
                    display.set_tooltip_text(Some(&e.to_string()));
                }
                None => {}
            }
        })
    };

    // Button connections
    let char_buttons = vec![
        (&btn0, '0'),
        (&btn1, '1'),
        (&btn2, '2'),
        (&btn3, '3'),
        (&btn4, '4'),
        (&btn5, '5'),
        (&btn6, '6'),
        (&btn7, '7'),
        (&btn8, '8'),
        (&btn9, '9'),
        (&dot_btn, '.'),
        (&add_btn, '+'),
        (&subtract_btn, '-'),
        (&multiply_btn, '*'),
        (&divide_btn, '/'),
        (&open_bracket_btn, '('),
        (&close_bracket_btn, ')'),
    ];

    for (button, ch) in char_buttons {
        let edit = edit.clone();
        button.connect_clicked(move |_| edit(&|input| push_char(input, ch)));
    }

    {
        let evaluate = evaluate.clone();
        equals_btn.connect_clicked(move |_| evaluate());
    }

    {
        let edit = edit.clone();
        clear_btn.connect_clicked(move |_| edit(&|input| input.clear()));
    }

    // Keyboard input mirrors button behaviour
    {
        let edit = edit.clone();
        let evaluate = evaluate.clone();

        let key_controller = gtk4::EventControllerKey::new();
        key_controller.connect_key_pressed(move |_, key, _, _| {
            use gtk4::gdk::Key;

            let ch = match key {
                Key::_0 | Key::KP_0 => Some('0'),
                Key::_1 | Key::KP_1 => Some('1'),
                Key::_2 | Key::KP_2 => Some('2'),
                Key::_3 | Key::KP_3 => Some('3'),
                Key::_4 | Key::KP_4 => Some('4'),
                Key::_5 | Key::KP_5 => Some('5'),
                Key::_6 | Key::KP_6 => Some('6'),
                Key::_7 | Key::KP_7 => Some('7'),
                Key::_8 | Key::KP_8 => Some('8'),
                Key::_9 | Key::KP_9 => Some('9'),
                Key::period | Key::KP_Decimal => Some('.'),
                Key::plus | Key::KP_Add => Some('+'),
                Key::minus | Key::KP_Subtract => Some('-'),
                Key::asterisk | Key::KP_Multiply => Some('*'),
                Key::slash | Key::KP_Divide => Some('/'),
                Key::parenleft => Some('('),
                Key::parenright => Some(')'),
                _ => None,
            };

            if let Some(ch) = ch {
                edit(&|input| push_char(input, ch));
                return glib::Propagation::Stop;
            }

            match key {
                Key::Return | Key::KP_Enter | Key::equal | Key::KP_Equal => evaluate(),
                Key::Escape | Key::Delete | Key::c | Key::C => edit(&|input| input.clear()),
                Key::BackSpace => edit(&|input| input.backspace()),
                _ => return glib::Propagation::Proceed,
            }

            glib::Propagation::Stop
        });
        window.add_controller(key_controller);
    }

    window.present();
}

/// Route a button/key character to the matching expression edit.
fn push_char(input: &mut ExpressionInput, ch: char) {
    match ch {
        '0'..='9' => input.push_digit(ch),
        '.' => input.push_decimal(),
        '+' | '-' | '*' | '/' => input.push_operator(ch),
        '(' => input.open_bracket(),
        ')' => input.close_bracket(),
        _ => {}
    }
}
