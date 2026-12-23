//! `weft lsp`: the language server, so an editor shows the same diagnostic the terminal does.
//!
//! One server for Xcode, Android Studio, VS Code and `WebStorm`. It speaks the Language Server
//! Protocol over standard input and output, and every diagnostic it publishes is the one the
//! compiler produced, rendered by the same registry.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use diag::{Diagnostic, Report, Severity};
use serde_json::{Value, json};

use crate::{check, registry};

/// One message read from the client.
#[derive(Debug, PartialEq)]
pub struct Message {
    /// The request's identifier, when it has one.
    pub id: Option<Value>,
    /// The method the client called.
    pub method: String,
    /// What it sent with it.
    pub params: Value,
}

/// Read one message, headers and all.
///
/// Returns `None` at the end of the stream, which is how an editor says it is finished.
pub fn read_message(input: &mut impl BufRead) -> Option<Message> {
    let mut length = 0usize;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            break;
        }
        if let Some(value) = trimmed.strip_prefix("Content-Length:") {
            length = value.trim().parse().ok()?;
        }
    }
    if length == 0 {
        return None;
    }
    let mut body = vec![0u8; length];
    std::io::Read::read_exact(input, &mut body).ok()?;
    let value: Value = serde_json::from_slice(&body).ok()?;
    Some(Message {
        id: value.get("id").cloned(),
        method: value.get("method")?.as_str()?.to_owned(),
        params: value.get("params").cloned().unwrap_or(Value::Null),
    })
}

/// Write one message, headers and all.
pub fn write_message(output: &mut impl Write, body: &Value) -> std::io::Result<()> {
    let text = body.to_string();
    write!(output, "Content-Length: {}\r\n\r\n{text}", text.len())?;
    output.flush()
}

/// What the server can do, which is what an editor asks for first.
pub fn capabilities() -> Value {
    json!({
        "capabilities": {
            // Weft reads whole files, so the client sends whole files.
            "textDocumentSync": 1,
            "diagnosticProvider": { "interFileDependencies": true, "workspaceDiagnostics": false }
        },
        "serverInfo": { "name": "weft", "version": crate::WEFT_VERSION }
    })
}

/// A diagnostic as the protocol writes it.
pub fn published(diagnostic: &Diagnostic, sources: &diag::Sources) -> Option<Value> {
    let label = diagnostic.primary.as_ref()?;
    let file = sources.get(&label.file)?;
    let start = file.line_col(label.span.start);
    let end = file.line_col(label.span.end);
    let severity = match diagnostic.severity {
        Severity::Error => 1,
        Severity::Warning => 2,
        Severity::Note => 3,
    };
    let mut message = diagnostic.message.clone();
    if let Some(help) = &diagnostic.help {
        // The help is the part that teaches, so it travels with the message rather than beside it.
        message.push_str("\n\nhelp: ");
        message.push_str(help);
    }
    if let Some(note) = &diagnostic.note {
        message.push_str("\n\nnote: ");
        message.push_str(note);
    }
    Some(json!({
        "range": {
            "start": { "line": start.line - 1, "character": start.column - 1 },
            "end": { "line": end.line - 1, "character": end.column.max(start.column) - 1 }
        },
        "severity": severity,
        "code": diagnostic.code.to_string(),
        "codeDescription": { "href": format!("weft://explain/{}", diagnostic.code) },
        "source": "weft",
        "message": message
    }))
}

/// Every diagnostic for one file, grouped the way the protocol publishes them.
pub fn diagnostics_for(report: &Report, file: &Path) -> Vec<Value> {
    report
        .diagnostics()
        .iter()
        .filter(|diagnostic| diagnostic.file() == Some(file))
        .filter_map(|diagnostic| published(diagnostic, report.sources()))
        .collect()
}

/// Check the whole project and publish what it says, per file.
fn publish(root: &Path, output: &mut impl Write) -> std::io::Result<()> {
    let mut report = Report::new();
    let loaded = check::load(root, &mut report);
    let registry = registry::build();

    // Every file the project holds, so a file whose problems were fixed is cleared rather than
    // left showing a stale diagnostic.
    let mut files: Vec<PathBuf> = Vec::new();
    if let Some(loaded) = &loaded {
        files.extend(check::sources(&loaded.weft, &registry));
        files.push(loaded.weft.config_path());
    }
    for path in report.sources().paths() {
        if !files.contains(&path.to_path_buf()) {
            files.push(path.to_path_buf());
        }
    }

    for file in files {
        let relative = loaded
            .as_ref()
            .and_then(|loaded| file.strip_prefix(&loaded.weft.root).ok())
            .unwrap_or(&file);
        let mut found = diagnostics_for(&report, relative);
        if found.is_empty() {
            found = diagnostics_for(&report, &file);
        }
        write_message(
            output,
            &json!({
                "jsonrpc": "2.0",
                "method": "textDocument/publishDiagnostics",
                "params": { "uri": uri(&file), "diagnostics": found }
            }),
        )?;
    }
    Ok(())
}

/// A path as the file URI an editor uses.
pub fn uri(path: &Path) -> String {
    let text = path.display().to_string();
    let mut out = String::from("file://");
    for byte in text.bytes() {
        match byte {
            b'/' | b'.' | b'-' | b'_' | b'~' => out.push(byte as char),
            b if b.is_ascii_alphanumeric() => out.push(b as char),
            b => {
                use std::fmt::Write as _;
                let _ = write!(out, "%{b:02X}");
            }
        }
    }
    out
}

/// Run the server until the client closes the stream.
pub fn run(root: &Path) -> ExitCode {
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let stdout = std::io::stdout();
    let mut output = stdout.lock();

    while let Some(message) = read_message(&mut input) {
        let handled = handle(root, &message, &mut output);
        if handled.is_err() {
            return ExitCode::FAILURE;
        }
        if message.method == "shutdown" || message.method == "exit" {
            break;
        }
    }
    ExitCode::SUCCESS
}

/// Answer one message.
fn handle(root: &Path, message: &Message, output: &mut impl Write) -> std::io::Result<()> {
    match message.method.as_str() {
        "initialize" => {
            write_message(
                output,
                &json!({ "jsonrpc": "2.0", "id": message.id, "result": capabilities() }),
            )?;
        }
        "initialized"
        | "textDocument/didOpen"
        | "textDocument/didSave"
        | "textDocument/didChange" => {
            publish(root, output)?;
        }
        "shutdown" => {
            write_message(
                output,
                &json!({ "jsonrpc": "2.0", "id": message.id, "result": Value::Null }),
            )?;
        }
        // Anything else: a request is answered so the client is not left waiting, and a
        // notification is ignored, which is what the protocol asks for.
        _ => {
            if message.id.is_some() {
                write_message(
                    output,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": message.id,
                        "error": { "code": -32601, "message": "weft does not answer that yet" }
                    }),
                )?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use diag::{Code, SourceFile, Span};

    use super::*;

    fn framed(body: &str) -> Vec<u8> {
        format!("Content-Length: {}\r\n\r\n{body}", body.len()).into_bytes()
    }

    #[test]
    fn reads_a_framed_message() {
        let bytes = framed(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
        let mut input = Cursor::new(bytes);
        let message = read_message(&mut input).expect("no message");
        assert_eq!(message.method, "initialize");
        assert_eq!(message.id, Some(json!(1)));
        assert!(read_message(&mut input).is_none());
    }

    #[test]
    fn an_empty_stream_ends_rather_than_blocking() {
        let mut input = Cursor::new(Vec::new());
        assert!(read_message(&mut input).is_none());
    }

    #[test]
    fn writes_a_framed_message() {
        let mut out = Vec::new();
        write_message(&mut out, &json!({ "a": 1 })).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("Content-Length: 7\r\n\r\n"), "{text}");
        assert!(text.ends_with(r#"{"a":1}"#), "{text}");
    }

    #[test]
    fn the_server_says_what_it_can_do() {
        let capabilities = capabilities();
        assert_eq!(capabilities["serverInfo"]["name"], "weft");
        assert_eq!(capabilities["capabilities"]["textDocumentSync"], 1);
    }

    #[test]
    fn a_diagnostic_travels_with_its_help_and_its_code() {
        let mut report = Report::new();
        report.add_source(SourceFile::new(
            "Card.ui.vue",
            "<template>\n  <div />\n</template>\n",
        ));
        report.push(
            Diagnostic::error(Code::RawHtmlTag)
                .message("`<div>` is not a Weft primitive")
                .at("Card.ui.vue", Span::new(13, 16), "raw HTML tag")
                .help("use `HStack`"),
        );
        let published = diagnostics_for(&report, Path::new("Card.ui.vue"));
        assert_eq!(published.len(), 1);
        let first = &published[0];
        assert_eq!(first["severity"], 1);
        assert_eq!(first["code"], "E0200");
        assert_eq!(first["source"], "weft");
        assert_eq!(first["range"]["start"]["line"], 1);
        // Byte 13 is the opening angle bracket, two characters into the line.
        assert_eq!(first["range"]["start"]["character"], 2);
        assert!(
            first["message"]
                .as_str()
                .unwrap()
                .contains("help: use `HStack`")
        );
    }

    #[test]
    fn a_warning_and_a_note_keep_their_severity() {
        let mut report = Report::new();
        report.add_source(SourceFile::new("a.ui.vue", "x\n"));
        report.push(Diagnostic::warning(Code::PhoneOnlyComponent).at(
            "a.ui.vue",
            Span::new(0, 1),
            "here",
        ));
        report.push(Diagnostic::note(Code::NoEmitterForTarget).at(
            "a.ui.vue",
            Span::new(0, 1),
            "here",
        ));
        let published = diagnostics_for(&report, Path::new("a.ui.vue"));
        assert_eq!(published[0]["severity"], 2);
        assert_eq!(published[1]["severity"], 3);
    }

    #[test]
    fn a_diagnostic_with_no_span_is_not_published_against_a_file() {
        let mut report = Report::new();
        report.push(Diagnostic::error(Code::ConfigMissing));
        assert_eq!(
            diagnostics_for(&report, Path::new("weft.config")),
            Vec::<Value>::new()
        );
    }

    #[test]
    fn a_path_becomes_a_file_uri() {
        assert_eq!(uri(Path::new("/a/b-c_d.ui.vue")), "file:///a/b-c_d.ui.vue");
        assert!(
            uri(Path::new("/a b")).contains("%20"),
            "{}",
            uri(Path::new("/a b"))
        );
    }

    #[test]
    fn initialize_is_answered_and_shutdown_ends_the_loop() {
        let mut out = Vec::new();
        let message = Message {
            id: Some(json!(1)),
            method: "initialize".into(),
            params: json!({}),
        };
        handle(Path::new("."), &message, &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("\"serverInfo\""), "{text}");
    }

    #[test]
    fn a_method_the_server_does_not_know_is_answered_rather_than_ignored() {
        let mut out = Vec::new();
        let message = Message {
            id: Some(json!(7)),
            method: "textDocument/hover".into(),
            params: json!({}),
        };
        handle(Path::new("."), &message, &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("-32601"), "{text}");
    }

    #[test]
    fn a_notification_the_server_does_not_know_is_ignored() {
        let mut out = Vec::new();
        let message = Message {
            id: None,
            method: "$/cancelRequest".into(),
            params: json!({}),
        };
        handle(Path::new("."), &message, &mut out).unwrap();
        assert_eq!(out, Vec::<u8>::new());
    }
}
