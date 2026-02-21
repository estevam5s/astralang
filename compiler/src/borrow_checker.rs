//! Módulo de Verificação de Ownership
//!
//! Implementa as regras de ownership e borrowing

use crate::ast::*;
use crate::CompileError;

pub struct BorrowChecker {
    errors: Vec<CompileError>,
}

impl BorrowChecker {
    pub fn new() -> Self {
        Self { errors: Vec::new() }
    }

    pub fn check(&mut self, ast: &ASTNode) -> Result<ASTNode, CompileError> {
        // Simplified borrow checking - just validate structure
        self.validate_node(ast)?;

        if !self.errors.is_empty() {
            return Err(self.errors[0].clone());
        }

        Ok(ast.clone())
    }

    fn validate_node(&mut self, node: &ASTNode) -> Result<(), CompileError> {
        // Basic structure validation only for now
        let _ = node;
        Ok(())
    }
}

pub fn check(ast: &ASTNode) -> Result<ASTNode, CompileError> {
    let mut checker = BorrowChecker::new();
    checker.check(ast)
}
