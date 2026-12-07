//! DUMPKIN by zfhassaan — dump and die for Laravel for Rust.
//!
//! [`dd`] and [`dump`] print PHP-style arrays for JSON, maps, lists, and calculations.
//! Register [`DumpkinServiceProvider`] so a browser shows the dump page.

use std::cell::RefCell;
use std::fmt::Debug;
use std::panic::Location;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::{Response, StatusCode};
use serde::Serialize;
use serde_json::Value;

const MARKER: &str = "dumpkin";

thread_local! {
    static DUMP: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Registers the dump-page error responder for HTTP requests that call [`dd`].
///
/// Add this provider in your application's `with_providers` callback:
///
/// ```ignore
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(dumpkin::DumpkinServiceProvider);
///     })
/// ```
pub struct DumpkinServiceProvider;

impl ServiceProvider for DumpkinServiceProvider {
    fn config(&self, _config: &mut Config, _env: &Env) {}

    fn register(&self, app: &mut Registrar) {
        app.errors()
            .respond(|response, error, _request| dump_response(error).unwrap_or(response));
    }
}

/// Dump `value` and stop the current request or command.
///
/// A browser receives a Symfony-style dump page when [`DumpkinServiceProvider`] is
/// registered. The same dump is included in the panic message so the terminal
/// shows it too.
///
/// `value` can be a number, a calculation, a `Vec`, a map, a `serde_json::Value`,
/// or any other serializable structure. Maps with non-string keys fall back to
/// Rust's debug format. For a PHP-style list of named values, use [`dd!`]:
///
/// ```ignore
/// dumpkin::dd!([
///     "salary" => salary,
///     "bonus" => bonus,
///     "net_salary" => gross_salary - total_expenses,
/// ]);
/// ```
#[track_caller]
pub fn dd(value: impl Serialize + Debug) -> ! {
    finish(dump_text(&value))
}

/// Dump named values, like PHP's `dd(["salary" => $salary, ...])`.
#[track_caller]
pub fn dd_labeled(entries: Vec<(String, String)>) -> ! {
    finish(format_labeled(&entries))
}

/// Dump several values, like PHP's `dd($salary, $bonus)`.
#[track_caller]
pub fn dd_values(values: Vec<String>) -> ! {
    finish(values.join("\n\n"))
}

/// Dump `value` and continue, like PHP's `dump($value)`.
#[track_caller]
pub fn dump(value: impl Serialize + Debug) {
    write_dump(dump_text(&value));
}

/// Dump named values and continue, like PHP's `dump(["salary" => $salary])`.
#[track_caller]
pub fn dump_labeled(entries: Vec<(String, String)>) {
    write_dump(format_labeled(&entries));
}

/// Dump several values and continue, like PHP's `dump($salary, $bonus)`.
#[track_caller]
pub fn dump_values(values: Vec<String>) {
    write_dump(values.join("\n\n"))
}

#[track_caller]
fn write_dump(debug: String) {
    let place = source_location(Location::caller());
    eprintln!("{debug}\n// {place}");
}

#[track_caller]
fn finish(debug: String) -> ! {
    let place = source_location(Location::caller());
    let plain = format!("{debug}\n// {place}");

    DUMP.with(|dump| *dump.borrow_mut() = Some(page(&debug, &place)));
    panic!("{MARKER}\n{plain}");
}

fn format_labeled(entries: &[(String, String)]) -> String {
    let mut body = String::from("[\n");

    for (index, (key, value)) in entries.iter().enumerate() {
        body.push_str("    ");
        body.push_str(key);
        body.push_str(" => ");
        body.push_str(&indent_continued(value, 4));
        if index + 1 != entries.len() {
            body.push(',');
        }
        body.push('\n');
    }

    body.push(']');
    body
}

fn indent_continued(value: &str, spaces: usize) -> String {
    let pad = " ".repeat(spaces);
    let mut lines = value.lines();
    let Some(first) = lines.next() else {
        return String::new();
    };
    let mut indented = first.to_owned();

    for line in lines {
        indented.push('\n');
        indented.push_str(&pad);
        indented.push_str(line);
    }

    indented
}

/// Dump one value, several values, or a PHP-style associative array, then continue.
///
/// ```ignore
/// dumpkin::dump!(salary + bonus);
/// dumpkin::dump!(["salary" => salary, "net_salary" => gross_salary - total_expenses]);
/// ```
#[macro_export]
macro_rules! dump {
    ([ $($key:expr => $value:expr),+ $(,)? ]) => {
        $crate::dump_labeled(::std::vec![$((::std::format!("{:?}", $key), $crate::dump_text(&$value))),+])
    };
    ($value:expr $(,)?) => {
        $crate::dump($value)
    };
    ($($value:expr),+ $(,)?) => {
        $crate::dump_values(::std::vec![$($crate::dump_text(&$value)),+])
    };
}

/// Dump one value, several values, or a PHP-style associative array, then stop.
///
/// ```ignore
/// dumpkin::dd!(salary + bonus);
/// dumpkin::dd!(vec![200, 350, 150]);
/// dumpkin::dd!(salary, bonus, net_salary);
/// dumpkin::dd!([
///     "result" => result,
///     "salary" => salary,
///     "net_salary" => gross_salary - total_expenses,
///     "status" => status,
/// ]);
/// ```
#[macro_export]
macro_rules! dd {
    ([ $($key:expr => $value:expr),+ $(,)? ]) => {
        $crate::dd_labeled(::std::vec![$((::std::format!("{:?}", $key), $crate::dump_text(&$value))),+])
    };
    ($value:expr $(,)?) => {
        $crate::dd($value)
    };
    ($($value:expr),+ $(,)?) => {
        $crate::dd_values(::std::vec![$($crate::dump_text(&$value)),+])
    };
}

/// Format a value for dump output (JSON when possible, otherwise [`Debug`]).
pub fn dump_text<T: Serialize + Debug + ?Sized>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(json) => format_json(&json),
        Err(_) => format!("{value:#?}"),
    }
}

fn format_json(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(boolean) => boolean.to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => format!("{text:?}"),
        Value::Array(items) => format_entries(
            items
                .iter()
                .map(format_json)
                .enumerate()
                .map(|(index, item)| (index.to_string(), item)),
        ),
        Value::Object(fields) => {
            format_entries(fields.iter().map(|(key, item)| (format!("{key:?}"), format_json(item))))
        }
    }
}

fn format_entries(entries: impl IntoIterator<Item = (String, String)>) -> String {
    let entries: Vec<_> = entries.into_iter().collect();
    let mut body = format!("array:{} [\n", entries.len());

    for (key, value) in entries {
        body.push_str("    ");
        body.push_str(&key);
        body.push_str(" => ");
        body.push_str(&indent_continued(&value, 4));
        body.push_str(",\n");
    }

    body.push(']');
    body
}

/// Turn a [`dd`] panic into an HTML dump response, if this error came from [`dd`].
pub fn dump_response(error: &laravel::Error) -> Option<Response> {
    if !error.to_string().contains(MARKER) {
        return None;
    }

    let html = DUMP.with(|dump| dump.borrow_mut().take())?;

    Some(
        Response::new((StatusCode::INTERNAL_SERVER_ERROR, laravel::axum::response::Html(html)))
            .with_header("cache-control", "no-store"),
    )
}

fn source_location(location: &Location<'_>) -> String {
    let file = location.file().replace('\\', "/");
    format!("{file}:{}", location.line())
}

fn page(debug: &str, location: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{location}</title>
<style>
body {{ margin: 0; background: #fff; color: #222; }}
pre.sf-dump {{
    display: block;
    white-space: pre-wrap;
    padding: 8px 12px;
    margin: 12px;
    overflow: auto;
    line-height: 1.45;
    font: 13px/1.45 Consolas, "SFMono-Regular", Menlo, Monaco, monospace;
    color: #FF8400;
    background: #18171B;
    border-radius: 4px;
}}
.sf-dump-str {{ color: #56DB3A; }}
.sf-dump-num {{ color: #1299DA; font-weight: bold; }}
.sf-dump-const {{ color: #A0A0A0; font-weight: bold; }}
.sf-dump-note {{ color: #1299DA; }}
.sf-dump-key {{ color: #fff; }}
.sf-dump-location {{
    margin: -4px 12px 16px;
    color: #666;
    font: 12px/1.4 Consolas, "SFMono-Regular", Menlo, Monaco, monospace;
}}
</style>
</head>
<body>
<pre class="sf-dump">{body}</pre>
<div class="sf-dump-location">// {location}</div>
</body>
</html>
"#,
        location = escape(location),
        body = highlight(debug),
    )
}

fn highlight(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut html = String::new();
    let mut index = 0;

    while index < chars.len() {
        let current = chars[index];

        if current == '"' {
            let start = index;
            index += 1;
            while index < chars.len() {
                if chars[index] == '\\' {
                    index += 2;
                    continue;
                }
                if chars[index] == '"' {
                    index += 1;
                    break;
                }
                index += 1;
            }
            html.push_str("<span class=\"sf-dump-str\">");
            html.push_str(&escape(&chars[start..index].iter().collect::<String>()));
            html.push_str("</span>");
            continue;
        }

        if current.is_ascii_digit() || (current == '-' && chars.get(index + 1).is_some_and(char::is_ascii_digit)) {
            let start = index;
            if current == '-' {
                index += 1;
            }
            while index < chars.len() && (chars[index].is_ascii_digit() || chars[index] == '.' || chars[index] == '_') {
                index += 1;
            }
            html.push_str("<span class=\"sf-dump-num\">");
            html.push_str(&escape(&chars[start..index].iter().collect::<String>()));
            html.push_str("</span>");
            continue;
        }

        if current.is_ascii_alphabetic() || current == '_' {
            let start = index;
            while index < chars.len() && (chars[index].is_ascii_alphanumeric() || chars[index] == '_') {
                index += 1;
            }
            let word: String = chars[start..index].iter().collect();
            let class = word_class(&word, next_significant(&chars, index));
            let escaped = escape(&word);
            if class.is_empty() {
                html.push_str(&escaped);
            } else {
                html.push_str("<span class=\"");
                html.push_str(class);
                html.push_str("\">");
                html.push_str(&escaped);
                html.push_str("</span>");
            }
            continue;
        }

        html.push_str(&escape(&current.to_string()));
        index += 1;
    }

    html
}

fn word_class(word: &str, next: Option<char>) -> &'static str {
    match word {
        "true" | "false" | "None" | "Some" => "sf-dump-const",
        _ if next == Some('{') || next == Some('(') => "sf-dump-note",
        _ if next == Some(':') => "sf-dump-key",
        _ => "",
    }
}

fn next_significant(chars: &[char], mut index: usize) -> Option<char> {
    while index < chars.len() && chars[index].is_whitespace() {
        index += 1;
    }
    chars.get(index).copied()
}

fn escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::dd;

    #[test]
    #[should_panic(expected = "\"shipped\"")]
    fn dd_stops_execution_after_dumping_the_value() {
        dd("shipped");
    }

    #[test]
    fn a_labeled_dump_keeps_every_named_value() {
        let text = super::format_labeled(&[
            ("\"salary\"".into(), "5000.0".into()),
            ("\"status\"".into(), "\"Eligible\"".into()),
        ]);

        assert!(text.contains("\"salary\" => 5000.0"));
        assert!(text.contains("\"status\" => \"Eligible\""));
    }

    #[test]
    #[should_panic(expected = "\"bonus\" => 2")]
    fn the_dd_macro_dumps_a_labeled_array() {
        dd!(["salary" => 10, "bonus" => 2]);
    }

    #[test]
    fn json_objects_arrays_and_maps_dump_like_php_arrays() {
        use std::collections::BTreeMap;

        let object = serde_json::json!({
            "salary": 5000,
            "expenses": [200, 350],
            "status": "Eligible"
        });
        let text = super::dump_text(&object);

        assert!(text.contains("\"salary\" => 5000"));
        assert!(text.contains("\"expenses\" => array:2 ["));
        assert!(text.contains("0 => 200"));
        assert!(text.contains("\"status\" => \"Eligible\""));
        assert!(!text.contains("Object"));

        let mut totals = BTreeMap::new();
        totals.insert("net_salary", 3800);
        let map = super::dump_text(&totals);
        assert!(map.contains("\"net_salary\" => 3800"));
        assert!(map.starts_with("array:1 ["));

        let salary = 5000.0_f64;
        let bonus = salary * 10.0 / 100.0;
        let labeled = super::format_labeled(&[
            ("\"salary\"".into(), super::dump_text(&salary)),
            ("\"bonus\"".into(), super::dump_text(&(salary + bonus))),
            ("\"expenses\"".into(), super::dump_text(&vec![200, 350])),
        ]);
        assert!(labeled.contains("\"salary\" => 5000"));
        assert!(labeled.contains("\"bonus\" => 5500"));
        assert!(labeled.contains("0 => 200"));
    }

    #[test]
    fn the_dump_page_colors_strings_numbers_and_fields() {
        let html = super::page("User {\n    name: \"Ada\",\n    id: 7,\n}", "app/Models/User.rs:12");

        assert!(html.contains("<span class=\"sf-dump-str\">\"Ada\"</span>"));
        assert!(html.contains("<span class=\"sf-dump-num\">7</span>"));
        assert!(html.contains("<span class=\"sf-dump-key\">name</span>"));
        assert!(html.contains("<span class=\"sf-dump-note\">User</span>"));
        assert!(html.contains("// app/Models/User.rs:12"));
    }
}
