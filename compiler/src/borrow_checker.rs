//! Módulo de Verificação de Ownership e Borrowing
//!
//! Implementa as regras de ownership, borrowing e lifetimes

use crate::ast::*;
use crate::CompileError;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
enum OwnershipState {
    Owned,
    BorrowedImmutable,
    BorrowedMutable,
    Moved,
}

pub struct BorrowChecker {
    errors: Vec<CompileError>,
    variable_owners: HashMap<String, OwnershipState>,
    borrow_count: HashMap<String, usize>,
}

impl BorrowChecker {
    pub fn new() -> Self {
        Self {
            errors: Vec::new(),
            variable_owners: HashMap::new(),
            borrow_count: HashMap::new(),
        }
    }

    pub fn check(&mut self, ast: &ASTNode) -> Result<ASTNode, CompileError> {
        self.validate_node(ast)?;

        if !self.errors.is_empty() {
            return Err(self.errors.remove(0));
        }

        Ok(ast.clone())
    }

    fn add_error(&mut self, message: String) {
        self.errors.push(CompileError {
            message,
            line: 0,
            column: 0,
            filename: String::new(),
        });
    }

    fn validate_node(&mut self, node: &ASTNode) -> Result<(), CompileError> {
        match node {
            ASTNode::Program(decls) => {
                for decl in decls {
                    self.validate_node(decl)?;
                }
            }
            ASTNode::Function(func) => {
                self.variable_owners.clear();
                self.borrow_count.clear();

                if let Some(body) = &func.body {
                    self.validate_node(&ASTNode::Block(body.clone()))?;
                }
            }
            ASTNode::Block(block) => {
                let prev_owners: HashMap<String, OwnershipState> = self.variable_owners.clone();
                let prev_borrows: HashMap<String, usize> = self.borrow_count.clone();

                for stmt in &block.stmts {
                    self.validate_node(stmt)?;
                }

                self.variable_owners = prev_owners;
                self.borrow_count = prev_borrows;
            }
            ASTNode::Let {
                name,
                value,
                var_type: _,
                is_mut,
            } => {
                self.validate_node(value)?;

                if *is_mut {
                    self.variable_owners
                        .insert(name.clone(), OwnershipState::Owned);
                } else {
                    self.variable_owners
                        .insert(name.clone(), OwnershipState::Owned);
                }
                self.borrow_count.insert(name.clone(), 0);
            }
            ASTNode::If(if_stmt) => {
                self.validate_node(&if_stmt.condition)?;
                self.validate_node(&ASTNode::Block(if_stmt.then_block.clone()))?;
                if let Some(else_block) = &if_stmt.else_block {
                    self.validate_node(else_block)?;
                }
            }
            ASTNode::While(while_stmt) => {
                self.validate_node(&while_stmt.condition)?;
                self.validate_node(&ASTNode::Block(while_stmt.body.clone()))?;
            }
            ASTNode::Loop(loop_stmt) => {
                self.validate_node(&ASTNode::Block(loop_stmt.body.clone()))?;
            }
            ASTNode::For(for_stmt) => {
                self.validate_node(&for_stmt.iter)?;
                self.variable_owners
                    .insert(for_stmt.var.clone(), OwnershipState::Owned);
                self.borrow_count.insert(for_stmt.var.clone(), 0);
                self.validate_node(&ASTNode::Block(for_stmt.body.clone()))?;
            }
            ASTNode::Match(match_stmt) => {
                self.validate_node(&match_stmt.expr)?;
                for arm in &match_stmt.arms {
                    self.validate_node(&arm.body)?;
                }
            }
            ASTNode::Return(_) => {}
            ASTNode::Break(_) => {}
            ASTNode::Continue => {}
            ASTNode::Throw(_) => {}
            ASTNode::Attempt(attempt_stmt) => {
                self.validate_node(&ASTNode::Block(attempt_stmt.try_block.clone()))?;
                self.validate_node(&ASTNode::Block(attempt_stmt.recover_block.clone()))?;
            }
            ASTNode::Module(module) => {
                for item in &module.items {
                    self.validate_node(item)?;
                }
            }
            ASTNode::Entity(decl) => {
                for method in &decl.methods {
                    self.validate_node(&ASTNode::Function(method.clone()))?;
                }
            }
            ASTNode::Struct(_)
            | ASTNode::Enum(_)
            | ASTNode::Contract(_)
            | ASTNode::Trait(_)
            | ASTNode::Impl(_)
            | ASTNode::Use(_)
            | ASTNode::Const(_) => {}
            ASTNode::Expr(expr) => {
                self.validate_expression(expr)?;
            }
        }
        Ok(())
    }

    fn validate_expression(&mut self, expr: &Expr) -> Result<(), CompileError> {
        match expr {
            Expr::Literal(_) => {}
            Expr::Identifier(name) => {
                if let Some(state) = self.variable_owners.get(name) {
                    if *state == OwnershipState::Moved {
                        self.add_error(format!(
                            "Variável '{}' foi movida e não pode ser usada",
                            name
                        ));
                    }
                }
            }
            Expr::Binary(_, left, right) => {
                self.validate_node(left)?;
                self.validate_node(right)?;
            }
            Expr::Unary(_, operand) => {
                self.validate_node(operand)?;
            }
            Expr::Call(func, args) => {
                self.validate_node(func)?;
                for arg in args {
                    self.validate_node(arg)?;
                }
            }
            Expr::MethodCall(obj, _, args) => {
                self.validate_node(obj)?;
                for arg in args {
                    self.validate_node(arg)?;
                }
            }
            Expr::StaticCall(obj, _, args) => {
                self.validate_node(obj)?;
                for arg in args {
                    self.validate_node(arg)?;
                }
            }
            Expr::FieldAccess(obj, _) => {
                self.validate_node(obj)?;
            }
            Expr::Index(obj, index) => {
                self.validate_node(obj)?;
                self.validate_node(index)?;
            }
            Expr::Ternary(cond, then, else_) => {
                self.validate_node(cond)?;
                self.validate_node(then)?;
                self.validate_node(else_)?;
            }
            Expr::Cast(expr, _) => {
                self.validate_node(expr)?;
            }
            Expr::TypeAnnotation(expr, _) => {
                self.validate_node(expr)?;
            }
            Expr::Closure(closure) => {
                self.validate_node(&ASTNode::Block(closure.body.clone()))?;
            }
            Expr::Block(block) => {
                self.validate_node(&ASTNode::Block(block.clone()))?;
            }
            Expr::ArrayLiteral(elems) => {
                for elem in elems {
                    self.validate_node(elem)?;
                }
            }
            Expr::Tuple(elems) => {
                for elem in elems {
                    self.validate_node(elem)?;
                }
            }
            Expr::TupleIndex(obj, _) => {
                self.validate_node(obj)?;
            }
            Expr::Assignment(name, value) => {
                self.validate_node(value)?;
                if let Some(state) = self.variable_owners.get(name) {
                    if *state == OwnershipState::BorrowedMutable {
                        self.add_error(format!("Não é possível atribuir a uma referência mutável"));
                    }
                }
                self.variable_owners
                    .insert(name.clone(), OwnershipState::Owned);
            }
            Expr::CompoundAssignment(_, left, right) => {
                self.validate_node(left)?;
                self.validate_node(right)?;
            }
            Expr::StructLiteral(_, fields) => {
                for field in fields {
                    self.validate_node(&field.value)?;
                }
            }
            Expr::EnumVariant(_, _, args) => {
                for arg in args {
                    self.validate_node(arg)?;
                }
            }
            Expr::Range(start, end, _) => {
                if let Some(s) = start {
                    self.validate_node(s)?;
                }
                if let Some(e) = end {
                    self.validate_node(e)?;
                }
            }
            Expr::Slice(arr, start, end) => {
                self.validate_node(arr)?;
                self.validate_node(start)?;
                self.validate_node(end)?;
            }
            Expr::Spawn(expr) => {
                self.validate_node(expr)?;
            }
            Expr::Await(expr) => {
                self.validate_node(expr)?;
            }
            Expr::Try(expr, _, block) => {
                self.validate_node(expr)?;
                self.validate_node(&ASTNode::Block(block.clone()))?;
            }
            Expr::Throw(expr) => {
                self.validate_node(expr)?;
            }
            Expr::Borrow(expr, is_mut) => {
                self.validate_node(expr)?;
                if *is_mut {
                } else {
                }
            }
            Expr::Move(expr) => {
                if let ASTNode::Expr(Expr::Identifier(name)) = expr.as_ref() {
                    if let Some(state) = self.variable_owners.get(name) {
                        if *state == OwnershipState::BorrowedMutable
                            || *state == OwnershipState::BorrowedImmutable
                        {
                            self.add_error(format!("Não é possível mover uma referência"));
                        }
                    }
                    self.variable_owners
                        .insert(name.clone(), OwnershipState::Moved);
                }
            }
        }
        Ok(())
    }
}

pub fn check(ast: &ASTNode) -> Result<ASTNode, CompileError> {
    let mut checker = BorrowChecker::new();
    checker.check(ast)
}
