//! Módulo LSP (Language Server Protocol)
//!
//! Implementa um servidor de linguagem para IDEs

use crate::ast::*;
use crate::lexer::{tokenize, Token, TokenType};
use crate::parser::Parser;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::thread;

pub struct LspServer {
    document_cache: Mutex<HashMap<String, String>>,
    ast_cache: Mutex<HashMap<String, ASTNode>>,
}

impl LspServer {
    pub fn new() -> Self {
        Self {
            document_cache: Mutex::new(HashMap::new()),
            ast_cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn start(&self) {
        println!("LSP Server started");

        let stdin = std::io::stdin();
        let mut stdout = std::io::stdout();

        loop {
            let mut input = String::new();
            match stdin.read_line(&mut input) {
                Ok(0) => break,
                Ok(_) => {
                    if let Some(response) = self.handle_message(&input) {
                        print!("Content-Length: {}\r\n\r\n{}", response.len(), response);
                        stdout.flush().unwrap();
                    }
                }
                Err(_) => break,
            }
        }
    }

    fn handle_message(&self, message: &str) -> Option<String> {
        if message.contains("\"method\":\"initialize\"") {
            return Some(self.initialize_response());
        }

        if message.contains("\"method\":\"textDocument/didOpen\"") {
            if let Some(uri) = self.extract_uri(message) {
                if let Some(content) = self.extract_content(message) {
                    self.update_document(&uri, &content);
                }
            }
            return Some(self.null_response());
        }

        if message.contains("\"method\":\"textDocument/didChange\"") {
            if let Some(uri) = self.extract_uri(message) {
                if let Some(content) = self.extract_content(message) {
                    self.update_document(&uri, &content);
                }
            }
            return Some(self.null_response());
        }

        if message.contains("\"method\":\"textDocument/completion\"") {
            return Some(self.completion_response(message));
        }

        if message.contains("\"method\":\"textDocument/definition\"") {
            return Some(self.definition_response(message));
        }

        if message.contains("\"method\":\"textDocument/references\"") {
            return Some(self.references_response(message));
        }

        if message.contains("\"method\":\"textDocument/hover\"") {
            return Some(self.hover_response(message));
        }

        if message.contains("\"method\":\"textDocument/diagnostic\"") {
            return Some(self.diagnostics_response(message));
        }

        None
    }

    fn initialize_response(&self) -> String {
        let response = r#"{"jsonrpc":"2.0","id":0,"result":{"capabilities":{"textDocumentSync":2,"completionProvider":{"triggerCharacters":[".","::"]},"definitionProvider":true,"referencesProvider":true,"hoverProvider":true,"diagnosticProvider":true}}}"#;
        format!("Content-Length: {}\r\n\r\n{}", response.len(), response)
    }

    fn null_response(&self) -> String {
        let response = r#"{"jsonrpc":"2.0","id":null,"result":null}"#;
        format!("Content-Length: {}\r\n\r\n{}", response.len(), response)
    }

    fn extract_uri(&self, message: &str) -> Option<String> {
        if let Some(start) = message.find("\"uri\":\"") {
            let start = start + 8;
            if let Some(end) = message[start..].find("\"") {
                return Some(message[start..start + end].to_string());
            }
        }
        None
    }

    fn extract_content(&self, message: &str) -> Option<String> {
        if let Some(start) = message.find("\"text\":\"") {
            let start = start + 8;
            let mut end = start;
            let mut escape = false;
            for (i, c) in message[start..].chars().enumerate() {
                if escape {
                    escape = false;
                    continue;
                }
                if c == '\\' {
                    escape = true;
                    continue;
                }
                if c == '"' {
                    end = start + i;
                    break;
                }
            }
            return Some(message[start..end].to_string());
        }
        None
    }

    fn update_document(&self, uri: &str, content: &str) {
        let mut cache = self.document_cache.lock().unwrap();
        cache.insert(uri.to_string(), content.to_string());

        drop(cache);

        if let Ok(tokens) = tokenize(content) {
            let mut parser = Parser::new(tokens);
            if let Ok(ast) = parser.parse() {
                let mut ast_cache = self.ast_cache.lock().unwrap();
                ast_cache.insert(uri.to_string(), ast);
            }
        }
    }

    fn get_position(&self, message: &str) -> Option<(usize, usize)> {
        if let Some(line_pos) = message.find("\"line\":") {
            let line_start = line_pos + 7;
            if let Some(line_end) = message[line_start..].find(",") {
                let line: usize = message[line_start..line_start + line_end].parse().ok()?;

                if let Some(char_pos) = message.find("\"character\":") {
                    let char_start = char_pos + 12;
                    if let Some(char_end) = message[char_start..].find("}") {
                        let character: usize =
                            message[char_start..char_start + char_end].parse().ok()?;
                        return Some((line, character));
                    }
                }
            }
        }
        None
    }

    fn completion_response(&self, message: &str) -> String {
        let completions = vec![
            CompletionItem {
                label: "fn".to_string(),
                detail: Some("Function declaration".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "let".to_string(),
                detail: Some("Variable declaration".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "mut".to_string(),
                detail: Some("Mutable variable".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "if".to_string(),
                detail: Some("If statement".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "else".to_string(),
                detail: Some("Else statement".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "for".to_string(),
                detail: Some("For loop".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "while".to_string(),
                detail: Some("While loop".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "loop".to_string(),
                detail: Some("Infinite loop".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "return".to_string(),
                detail: Some("Return statement".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "entity".to_string(),
                detail: Some("Entity (class)".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "struct".to_string(),
                detail: Some("Struct definition".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "enum".to_string(),
                detail: Some("Enum definition".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "module".to_string(),
                detail: Some("Module declaration".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "use".to_string(),
                detail: Some("Import statement".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "pub".to_string(),
                detail: Some("Public visibility".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "async".to_string(),
                detail: Some("Async function".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "spawn".to_string(),
                detail: Some("Spawn thread".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "i32".to_string(),
                detail: Some("32-bit integer".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "i64".to_string(),
                detail: Some("64-bit integer".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "f64".to_string(),
                detail: Some("64-bit float".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "bool".to_string(),
                detail: Some("Boolean".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "str".to_string(),
                detail: Some("String".to_string()),
                ..Default::default()
            },
            CompletionItem {
                label: "String".to_string(),
                detail: Some("String type".to_string()),
                ..Default::default()
            },
        ];

        let response = LspResponse {
            jsonrpc: "2.0".to_string(),
            id: Some(serde_json::Value::Number(serde_json::Number::from(1))),
            result: Some(serde_json::json!({
                "isIncomplete": false,
                "items": completions
            })),
            error: None,
        };

        let json = serde_json::to_string(&response).unwrap_or_default();
        format!("Content-Length: {}\r\n\r\n{}", json.len(), json)
    }

    fn definition_response(&self, message: &str) -> String {
        let response = LspResponse {
            jsonrpc: "2.0".to_string(),
            id: Some(serde_json::Value::Number(serde_json::Number::from(2))),
            result: Some(serde_json::json!(null)),
            error: None,
        };

        let json = serde_json::to_string(&response).unwrap_or_default();
        format!("Content-Length: {}\r\n\r\n{}", json.len(), json)
    }

    fn references_response(&self, message: &str) -> String {
        let response = LspResponse {
            jsonrpc: "2.0".to_string(),
            id: Some(serde_json::Value::Number(serde_json::Number::from(3))),
            result: Some(serde_json::json!([])),
            error: None,
        };

        let json = serde_json::to_string(&response).unwrap_or_default();
        format!("Content-Length: {}\r\n\r\n{}", json.len(), json)
    }

    fn hover_response(&self, message: &str) -> String {
        let response = LspResponse {
            jsonrpc: "2.0".to_string(),
            id: Some(serde_json::Value::Number(serde_json::Number::from(4))),
            result: Some(serde_json::json!({
                "contents": {
                    "kind": "markdown",
                    "value": "AstraLang - A compiled programming language"
                }
            })),
            error: None,
        };

        let json = serde_json::to_string(&response).unwrap_or_default();
        format!("Content-Length: {}\r\n\r\n{}", json.len(), json)
    }

    fn diagnostics_response(&self, message: &str) -> String {
        if let Some(uri) = self.extract_uri(message) {
            let cache = self.document_cache.lock().unwrap();
            if let Some(content) = cache.get(&uri) {
                if let Ok(tokens) = tokenize(content) {
                    let mut parser = Parser::new(tokens);
                    if let Err(e) = parser.parse() {
                        let diagnostics = vec![Diagnostic {
                            range: Range {
                                start: Position {
                                    line: e.line,
                                    character: e.column,
                                },
                                end: Position {
                                    line: e.line,
                                    character: e.column + 1,
                                },
                            },
                            severity: Some(1),
                            message: e.message,
                            ..Default::default()
                        }];

                        let response = LspResponse {
                            jsonrpc: "2.0".to_string(),
                            id: Some(serde_json::Value::Number(serde_json::Number::from(5))),
                            result: Some(serde_json::json!({
                                "items": diagnostics
                            })),
                            error: None,
                        };

                        let json = serde_json::to_string(&response).unwrap_or_default();
                        return format!("Content-Length: {}\r\n\r\n{}", json.len(), json);
                    }
                }
            }
        }

        let response = LspResponse {
            jsonrpc: "2.0".to_string(),
            id: Some(serde_json::Value::Number(serde_json::Number::from(5))),
            result: Some(serde_json::json!({ "items": [] })),
            error: None,
        };

        let json = serde_json::to_string(&response).unwrap_or_default();
        format!("Content-Length: {}\r\n\r\n{}", json.len(), json)
    }
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct LspResponse {
    jsonrpc: String,
    #[serde(rename = "id")]
    id: Option<serde_json::Value>,
    #[serde(rename = "result")]
    result: Option<serde_json::Value>,
    #[serde(rename = "error")]
    error: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct CompletionItem {
    #[serde(rename = "label")]
    label: String,
    #[serde(rename = "detail")]
    detail: Option<String>,
    #[serde(rename = "insertText")]
    insert_text: Option<String>,
    #[serde(rename = "kind")]
    kind: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct Diagnostic {
    #[serde(rename = "range")]
    range: Range,
    #[serde(rename = "severity")]
    severity: Option<i32>,
    #[serde(rename = "message")]
    message: String,
    #[serde(rename = "source")]
    source: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct Range {
    #[serde(rename = "start")]
    start: Position,
    #[serde(rename = "end")]
    end: Position,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct Position {
    #[serde(rename = "line")]
    line: usize,
    #[serde(rename = "character")]
    character: usize,
}

pub fn run_lsp() {
    let server = LspServer::new();
    server.start();
}
