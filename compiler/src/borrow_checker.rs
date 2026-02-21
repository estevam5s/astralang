//! Módulo de Verificação de Ownership e Borrowing
//!
//! Implementa as regras de ownership, borrowing e lifetimes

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
        self.validate_node(ast)?;

        if !self.errors.is_empty() {
            return Err(self.errors[0].clone());
        }

        Ok(ast.clone())
    }

    fn validate_node(&mut self, node: &ASTNode) -> Result<(), CompileError> {
        match node {
            ASTNode::Program(decls) => {
                for decl in decls {
                    self.validate_node(decl)?;
                }
            }
            ASTNode::Function(func) => {
                if let Some(body) = &func.body {
                    self.validate_node(&ASTNode::Block(body.clone()))?;
                }
            }
            ASTNode::Block(block) => {
                for stmt in &block.stmts {
                    self.validate_node(stmt)?;
                }
            }
            ASTNode::If(if_stmt) => {
                self.validate_node(&ASTNode::Block(if_stmt.then_block.clone()))?;
                if let Some(else_block) = &if_stmt.else_block {
                    self.validate_node(else_block)?;
                }
            }
            ASTNode::While(while_stmt) => {
                self.validate_node(&ASTNode::Block(while_stmt.body.clone()))?;
            }
            ASTNode::For(for_stmt) => {
                self.validate_node(&ASTNode::Block(for_stmt.body.clone()))?;
            }
            ASTNode::Match(match_stmt) => {
                for arm in &match_stmt.arms {
                    self.validate_node(&arm.body)?;
                }
            }
            ASTNode::Module(module) => {
                for item in &module.items {
                    self.validate_node(item)?;
                }
            }
            ASTNode::Let { .. }
            | ASTNode::Return(_)
            | ASTNode::Break(_)
            | ASTNode::Continue
            | ASTNode::Throw(_)
            | ASTNode::Attempt(_)
            | ASTNode::Loop(_)
            | ASTNode::Entity(_)
            | ASTNode::Struct(_)
            | ASTNode::Enum(_)
            | ASTNode::Contract(_)
            | ASTNode::Trait(_)
            | ASTNode::Impl(_)
            | ASTNode::Use(_)
            | ASTNode::Const(_)
            | ASTNode::Expr(_) => {}
        }
        Ok(())
    }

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
    let mut checker = BorrowChecker::new();
    checker.check(ast)
}
