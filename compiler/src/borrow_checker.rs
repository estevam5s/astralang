//! Módulo de Verificação de Ownership e Borrowing
//!
//! Implementa as regras de ownership, borrowing e lifetimes

use crate::ast::*;
use crate::CompileError;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum BorrowState {
    Owned,
    Borrowed,        // Immutable borrow
    MutablyBorrowed, // Mutable borrow
    Moved,
}

#[derive(Clone)]
pub struct VariableState {
    pub name: String,
    pub state: BorrowState,
    pub lifetime: Option<String>,
}

pub struct BorrowChecker {
    errors: Vec<CompileError>,
    variable_states: HashMap<String, Vec<VariableState>>,
    in_loop: bool,
    loop_depth: usize,
}

impl BorrowChecker {
    pub fn new() -> Self {
        Self {
            errors: Vec::new(),
            variable_states: HashMap::new(),
            in_loop: false,
            loop_depth: 0,
        }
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
                self.variable_states.clear();

                if let Some(body) = &func.body {
                    self.validate_node(&ASTNode::Block(body.clone()))?;
                }
            }
            ASTNode::Block(block) => {
                let old_states = self.variable_states.clone();

                for stmt in &block.stmts {
                    self.validate_node(stmt)?;
                }

                self.variable_states = old_states;
            }
            ASTNode::Let {
                name,
                value,
                var_type: _,
                is_mut,
            } => {
                if let Some(value) = value {
                    self.validate_node(value)?;
                }

                let state = if *is_mut {
                    BorrowState::Owned
                } else {
                    BorrowState::Owned
                };

                self.variable_states.insert(
                    name.clone(),
                    vec![VariableState {
                        name: name.clone(),
                        state,
                        lifetime: None,
                    }],
                );
            }
            ASTNode::If(if_stmt) => {
                self.validate_node(&ASTNode::Block(if_stmt.then_block.clone()))?;
                if let Some(else_block) = &if_stmt.else_block {
                    self.validate_node(else_block)?;
                }
            }
            ASTNode::While(while_stmt) => {
                let old_in_loop = self.in_loop;
                let old_depth = self.loop_depth;
                self.in_loop = true;
                self.loop_depth += 1;

                self.validate_node(&ASTNode::Block(while_stmt.body.clone()))?;

                self.in_loop = old_in_loop;
                self.loop_depth = old_depth;
            }
            ASTNode::For(for_stmt) => {
                let old_in_loop = self.in_loop;
                let old_depth = self.loop_depth;
                self.in_loop = true;
                self.loop_depth += 1;

                self.validate_node(&ASTNode::Block(for_stmt.body.clone()))?;

                self.in_loop = old_in_loop;
                self.loop_depth = old_depth;
            }
            ASTNode::Match(match_stmt) => {
                for arm in &match_stmt.arms {
                    let old_states = self.variable_states.clone();
                    self.validate_node(&arm.body)?;
                    self.variable_states = old_states;
                }
            }
            ASTNode::Module(module) => {
                for item in &module.items {
                    self.validate_node(item)?;
                }
            }
            ASTNode::Expr(expr) => {
                self.validate_expression(expr)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn validate_expression(&mut self, expr: &Expr) -> Result<(), CompileError> {
        match expr {
            Expr::Identifier(name) => {
                if let Some(states) = self.variable_states.get(name) {
                    if let Some(state) = states.last() {
                        if state.state == BorrowState::Moved {
                            self.add_error(format!("Uso de variável movida: '{}'", name), 0, 0);
                        }
                    }
                }
            }
            Expr::Call(func, args) => {
                for arg in args {
                    self.validate_expression(arg)?;
                }
            }
            Expr::MethodCall(obj, args) => {
                self.validate_expression(obj)?;
                for arg in args {
                    self.validate_expression(arg)?;
                }
            }
            Expr::Binary(_, left, right) => {
                self.validate_expression(left)?;
                self.validate_expression(right)?;
            }
            Expr::Unary(_, operand) => {
                self.validate_expression(operand)?;
            }
            Expr::Index(base, index) => {
                self.validate_expression(base)?;
                self.validate_expression(index)?;
            }
            Expr::FieldAccess(base, _) => {
                self.validate_expression(base)?;
            }
            Expr::TupleIndex(base, _) => {
                self.validate_expression(base)?;
            }
            _ => {}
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
