//! Compilador da linguagem AstraLang
//!
//! Módulos principais do compilador

pub mod ast;
pub mod borrow_checker;
pub mod codegen;
pub mod docgen;
pub mod formatter;
pub mod ir;
pub mod lexer;
pub mod optimizer;
pub mod parser;
pub mod semantic_analysis;
pub mod type_system;

use std::path::Path;

/// Resultado da compilação
#[derive(Debug)]
pub struct CompileResult {
    pub success: bool,
    pub output_file: Option<String>,
    pub errors: Vec<CompileError>,
}

/// Erro de compilação
#[derive(Debug, Clone)]
pub struct CompileError {
    pub message: String,
    pub line: usize,
    pub column: usize,
    pub filename: String,
}

/// Compila um arquivo fonte
pub fn compile(source: &str, output: &Path) -> CompileResult {
    // 1. Análise léxica
    eprintln!("[DEBUG] Starting lexical analysis...");
    let tokens = match lexer::tokenize(source) {
        Ok(t) => t,
        Err(e) => {
            return CompileResult {
                success: false,
                output_file: None,
                errors: vec![e],
            }
        }
    };
    eprintln!("[DEBUG] Lexical analysis done, starting parsing...");

    // 2. Análise sintática
    let ast = match parser::parse(tokens) {
        Ok(a) => a,
        Err(e) => {
            return CompileResult {
                success: false,
                output_file: None,
                errors: vec![e],
            }
        }
    };
    eprintln!("[DEBUG] Parsing done, starting semantic analysis...");

    // 3. Análise semântica
    let ast = match semantic_analysis::analyze(&ast) {
        Ok(a) => a,
        Err(e) => {
            return CompileResult {
                success: false,
                output_file: None,
                errors: vec![e],
            }
        }
    };

    // 4. Verificação de tipos
    eprintln!("[DEBUG] Semantic analysis done, starting type checking...");
    let ast = match type_system::check(&ast) {
        Ok(a) => a,
        Err(e) => {
            return CompileResult {
                success: false,
                output_file: None,
                errors: vec![e],
            }
        }
    };

    // 5. Verificação de ownership
    eprintln!("[DEBUG] Type checking done, starting borrow checker...");
    let ast = match borrow_checker::check(&ast) {
        Ok(a) => a,
        Err(e) => {
            return CompileResult {
                success: false,
                output_file: None,
                errors: vec![e],
            }
        }
    };

    // 6. Otimização
    eprintln!("[DEBUG] Borrow checking done, starting optimization...");
    let optimized = optimizer::optimize(&ast);

    // 7. Geração de IR
    eprintln!("[DEBUG] Optimization done, starting IR generation...");
    let ir = ir::generate_ir(&optimized);

    // 8. Geração de código LLVM
    eprintln!("[DEBUG] IR generation done, starting code generation...");
    match codegen::generate(&ir, output) {
        Ok(output_file) => CompileResult {
            success: true,
            output_file: Some(output_file),
            errors: vec![],
        },
        Err(e) => CompileResult {
            success: false,
            output_file: None,
            errors: vec![e],
        },
    }
}

/// Compila para IR apenas (sem código de máquina)
pub fn compile_to_ir(source: &str) -> Result<ir::IRModule, CompileError> {
    let tokens = lexer::tokenize(source).map_err(|e| e)?;
    let ast = parser::parse(tokens).map_err(|e| e)?;
    let ast = semantic_analysis::analyze(&ast).map_err(|e| e)?;
    let ast = type_system::check(&ast).map_err(|e| e)?;
    let ast = borrow_checker::check(&ast).map_err(|e| e)?;
    let optimized = optimizer::optimize(&ast);
    let ir = ir::generate_ir(&optimized);
    Ok(ir)
}

/// Versão do compilador
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
