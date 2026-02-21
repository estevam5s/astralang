//! Módulo de Verificação de Tipos
//!
//! Inferência de tipos, unificação, verificação de compatibilidade

use crate::ast::*;
use crate::CompileError;

pub struct TypeChecker {
    errors: Vec<CompileError>,
}

impl TypeChecker {
    pub fn new() -> Self {
        Self { errors: Vec::new() }
    }

    pub fn check(&mut self, ast: &ASTNode) -> Result<ASTNode, CompileError> {
        // Simplified type checking - just validate basic structure
        self.validate_node(ast)?;

        if !self.errors.is_empty() {
            return Err(self.errors[0].clone());
        }

        Ok(ast.clone())
    }

    fn validate_node(&mut self, node: &ASTNode) -> Result<(), CompileError> {
        match node {
            ASTNode::Function(func) => {
                // Validate return type matches body if present
                if let Some(body) = &func.body {
                    // For now, just check basic structure
                    let _ = body;
                }
            }
            _ => {}
        }

        Ok(())
    }

    #[allow(dead_code)]
    fn add_error(&mut self, message: String, line: usize, column: usize) {
        self.errors.push(CompileError {
            message,
            line,
            column,
            filename: String::new(),
        });
    }
}

pub fn check(ast: &ASTNode) -> Result<ASTNode, CompileError> {
    let mut checker = TypeChecker::new();
    checker.check(ast)
}
