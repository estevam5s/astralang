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

#[derive(Clone, Debug)]
struct VariableInfo {
    state: OwnershipState,
    is_mutable: bool,
}

pub struct BorrowChecker {
    errors: Vec<CompileError>,
    variables: HashMap<String, VariableInfo>,
    scope_depth: usize,
    loop_depth: usize,
}

impl BorrowChecker {
    pub fn new() -> Self {
        Self {
            errors: Vec::new(),
            variables: HashMap::new(),
            scope_depth: 0,
            loop_depth: 0,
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
                self.variables.clear();
                self.scope_depth = 0;
                self.loop_depth = 0;

                for param in &func.params {
                    self.variables.insert(
                        param.name.clone(),
                        VariableInfo {
                            state: OwnershipState::Owned,
                            is_mutable: param.is_mut,
                        },
                    );
                }

                if let Some(body) = &func.body {
                    self.validate_node(&ASTNode::Block(body.clone()))?;
                }
            }
            ASTNode::Block(block) => {
                self.scope_depth += 1;
                let prev_variables = self.variables.clone();

                for stmt in &block.stmts {
                    self.validate_node(stmt)?;
                }

                self.variables = prev_variables;
                self.scope_depth -= 1;
            }
            ASTNode::Let {
                name,
                value,
                var_type: _,
                is_mut,
            } => {
                self.validate_node(value)?;

                self.variables.insert(
                    name.clone(),
                    VariableInfo {
                        state: OwnershipState::Owned,
                        is_mutable: *is_mut,
                    },
                );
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
                self.loop_depth += 1;
                self.validate_node(&ASTNode::Block(while_stmt.body.clone()))?;
                self.loop_depth -= 1;
            }
            ASTNode::Loop(loop_stmt) => {
                self.loop_depth += 1;
                self.validate_node(&ASTNode::Block(loop_stmt.body.clone()))?;
                self.loop_depth -= 1;
            }
            ASTNode::For(for_stmt) => {
                self.validate_node(&for_stmt.iter)?;

                self.variables.insert(
                    for_stmt.var.clone(),
                    VariableInfo {
                        state: OwnershipState::Owned,
                        is_mutable: false,
                    },
                );

                self.loop_depth += 1;
                self.validate_node(&ASTNode::Block(for_stmt.body.clone()))?;
                self.loop_depth -= 1;
            }
            ASTNode::Match(match_stmt) => {
                self.validate_node(&match_stmt.expr)?;
                for arm in &match_stmt.arms {
                    self.validate_node(&arm.body)?;
                }
            }
            ASTNode::Return(_) => {
                self.mark_all_variables_moved();
            }
            ASTNode::Break(_) | ASTNode::Continue => {
                if self.loop_depth == 0 {
                    self.add_error("Loop control statement outside of loop".to_string());
                }
            }
            ASTNode::Throw(_) => {}
            ASTNode::Attempt(attempt_stmt) => {
                self.validate_node(&ASTNode::Block(attempt_stmt.try_block.clone()))?;

                let prev_vars = self.variables.clone();
                self.variables.insert(
                    attempt_stmt.catch_var.clone(),
                    VariableInfo {
                        state: OwnershipState::Owned,
                        is_mutable: true,
                    },
                );
                self.validate_node(&ASTNode::Block(attempt_stmt.recover_block.clone()))?;
                self.variables = prev_vars;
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
            ASTNode::Impl(decl) => {
                for method in &decl.methods {
                    self.validate_node(&ASTNode::Function(method.clone()))?;
                }
            }
            ASTNode::Struct(_)
            | ASTNode::Enum(_)
            | ASTNode::Contract(_)
            | ASTNode::Trait(_)
            | ASTNode::Use(_)
            | ASTNode::Const(_)
            | ASTNode::Static(_) => {}
            ASTNode::Expr(expr) => {
                self.validate_expression(expr)?;
            }
        }
        Ok(())
    }

    fn mark_all_variables_moved(&mut self) {
        for var in self.variables.values_mut() {
            if var.state == OwnershipState::Owned {
                var.state = OwnershipState::Moved;
            }
        }
    }

    fn validate_expression(&mut self, expr: &Expr) -> Result<(), CompileError> {
        match expr {
            Expr::Literal(_) => {}
            Expr::Identifier(name) => {
                if let Some(info) = self.variables.get(name) {
                    if info.state == OwnershipState::Moved {
                        self.add_error(format!("Uso de variável movida: '{}'", name));
                    }
                }
            }
            Expr::Binary(_, left, right) => {
                self.validate_node(left)?;
                self.validate_node(right)?;
            }
            Expr::Unary(op, operand) => match op {
                UnaryOp::Ref => self.mark_borrow(operand, false)?,
                UnaryOp::MutRef => self.mark_borrow(operand, true)?,
                _ => self.validate_node(operand)?,
            },
            Expr::Call(func, args) => {
                self.validate_node(func)?;
                for arg in args {
                    self.validate_node(arg)?;
                    self.mark_as_moved(&Box::new(arg.clone()))?;
                }
            }
            Expr::MethodCall(obj, _, args) => {
                self.validate_node(obj)?;
                for arg in args {
                    self.validate_node(arg)?;
                    self.mark_as_moved(&Box::new(arg.clone()))?;
                }
            }
            Expr::StaticCall(obj, _, args) => {
                self.validate_node(obj)?;
                for arg in args {
                    self.validate_node(arg)?;
                    self.mark_as_moved(&Box::new(arg.clone()))?;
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
                for param in &closure.params {
                    self.variables.insert(
                        param.name.clone(),
                        VariableInfo {
                            state: OwnershipState::Owned,
                            is_mutable: param.is_mut,
                        },
                    );
                }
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

                if let Some(info) = self.variables.get(name) {
                    if info.state == OwnershipState::BorrowedMutable {
                        self.add_error(
                            "Não é possível atribuir a uma referência mutável ativa".to_string(),
                        );
                    }
                }

                self.variables.insert(
                    name.clone(),
                    VariableInfo {
                        state: OwnershipState::Owned,
                        is_mutable: true,
                    },
                );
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
                self.mark_borrow(expr, *is_mut)?;
            }
            Expr::Move(expr) => {
                self.mark_as_moved(expr)?;
            }
        }
        Ok(())
    }

    fn mark_borrow(&mut self, node: &Box<ASTNode>, is_mut: bool) -> Result<(), CompileError> {
        self.validate_node(node)?;

        if let ASTNode::Expr(Expr::Identifier(name)) = node.as_ref() {
            let current = self.variables.get(name).cloned();

            if let Some(info) = current {
                let new_state = if is_mut {
                    if info.state == OwnershipState::BorrowedImmutable
                        || info.state == OwnershipState::BorrowedMutable
                    {
                        self.add_error(format!(
                            "Não é possível criar referência mutável de '{}' que já possui referência",
                            name
                        ));
                    }
                    OwnershipState::BorrowedMutable
                } else {
                    if info.state == OwnershipState::BorrowedMutable {
                        self.add_error(format!(
                            "Não é possível criar referência imutável de '{}' que já possui referência mutável",
                            name
                        ));
                    }
                    OwnershipState::BorrowedImmutable
                };

                self.variables.insert(
                    name.clone(),
                    VariableInfo {
                        state: new_state,
                        is_mutable: info.is_mutable,
                    },
                );
            }
        }

        Ok(())
    }

    fn mark_as_moved(&mut self, node: &Box<ASTNode>) -> Result<(), CompileError> {
        if let ASTNode::Expr(Expr::Identifier(name)) = node.as_ref() {
            if let Some(info) = self.variables.get(name) {
                if info.state == OwnershipState::Owned {
                    self.variables.insert(
                        name.clone(),
                        VariableInfo {
                            state: OwnershipState::Moved,
                            is_mutable: info.is_mutable,
                        },
                    );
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
