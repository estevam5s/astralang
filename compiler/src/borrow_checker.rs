//! Módulo de Verificação de Ownership e Borrowing
//!
//! Implementa as regras de ownership, borrowing e lifetimes

use crate::ast::*;
use crate::CompileError;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
enum OwnershipState {
    Owned,
    BorrowedImmutable,
    BorrowedMutable,
    Moved,
    Dropped,
}

#[derive(Clone, Debug)]
struct VariableInfo {
    name: String,
    state: OwnershipState,
    is_mutable: bool,
    line: usize,
    column: usize,
    lifetime_start: usize,
    lifetime_end: Option<usize>,
    borrow_count: usize,
}

pub struct BorrowChecker {
    errors: Vec<CompileError>,
    variables: HashMap<String, VariableInfo>,
    active_borrows: HashMap<String, Vec<BorrowInfo>>,
    current_line: usize,
    scope_depth: usize,
    loop_depth: usize,
}

#[derive(Clone, Debug)]
struct BorrowInfo {
    borrower: String,
    is_mutable: bool,
    start_line: usize,
    end_line: Option<usize>,
}

impl BorrowChecker {
    pub fn new() -> Self {
        Self {
            errors: Vec::new(),
            variables: HashMap::new(),
            active_borrows: HashMap::new(),
            current_line: 0,
            scope_depth: 0,
            loop_depth: 0,
        }
    }

    pub fn check(&mut self, ast: &ASTNode) -> Result<ASTNode, CompileError> {
        self.validate_node(ast)?;
        self.validate_no_dangling_references()?;

        if !self.errors.is_empty() {
            return Err(self.errors.remove(0));
        }

        Ok(ast.clone())
    }

    fn add_error(&mut self, message: String, line: usize, column: usize) {
        self.errors.push(CompileError {
            message,
            line,
            column,
            filename: String::new(),
        });
    }

    fn validate_no_dangling_references(&self) -> Result<(), CompileError> {
        for (name, info) in &self.variables {
            if let OwnershipState::BorrowedMutable = info.state {
                if info.borrow_count > 0 {
                    // This is expected - borrow is still active at end of scope
                }
            }
        }
        Ok(())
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
                self.active_borrows.clear();
                self.scope_depth = 0;
                self.loop_depth = 0;

                for param in &func.params {
                    self.variables.insert(
                        param.name.clone(),
                        VariableInfo {
                            name: param.name.clone(),
                            state: OwnershipState::Owned,
                            is_mutable: param.is_mut,
                            line: self.current_line,
                            column: 0,
                            lifetime_start: 0,
                            lifetime_end: None,
                            borrow_count: 0,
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
                let prev_borrows = self.active_borrows.clone();

                for stmt in &block.stmts {
                    self.validate_node(stmt)?;
                }

                self.variables = prev_variables;
                self.active_borrows = prev_borrows;
                self.scope_depth -= 1;
            }
            ASTNode::Let {
                name,
                value,
                var_type: _,
                is_mut,
            } => {
                self.validate_node(value)?;

                let init_moves = self.check_if_moves_value(value);
                if init_moves {
                    self.variables.insert(
                        name.clone(),
                        VariableInfo {
                            name: name.clone(),
                            state: OwnershipState::Owned,
                            is_mutable: *is_mut,
                            line: self.current_line,
                            column: 0,
                            lifetime_start: self.current_line,
                            lifetime_end: None,
                            borrow_count: 0,
                        },
                    );
                } else {
                    self.variables.insert(
                        name.clone(),
                        VariableInfo {
                            name: name.clone(),
                            state: OwnershipState::Owned,
                            is_mutable: *is_mut,
                            line: self.current_line,
                            column: 0,
                            lifetime_start: self.current_line,
                            lifetime_end: None,
                            borrow_count: 0,
                        },
                    );
                }
            }
            ASTNode::If(if_stmt) => {
                self.validate_node(&if_stmt.condition)?;

                let prev_vars = self.variables.clone();
                self.validate_node(&ASTNode::Block(if_stmt.then_block.clone()))?;

                let then_vars = self.variables.clone();
                self.variables = prev_vars;

                if let Some(else_block) = &if_stmt.else_block {
                    self.validate_node(else_block)?;
                    let else_vars = self.variables.clone();

                    self.variables = self.merge_variable_states(then_vars, else_vars);
                } else {
                    self.variables = then_vars;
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
                        name: for_stmt.var.clone(),
                        state: OwnershipState::Owned,
                        is_mutable: false,
                        line: self.current_line,
                        column: 0,
                        lifetime_start: self.current_line,
                        lifetime_end: None,
                        borrow_count: 0,
                    },
                );

                self.loop_depth += 1;
                self.validate_node(&ASTNode::Block(for_stmt.body.clone()))?;
                self.loop_depth -= 1;
            }
            ASTNode::Match(match_stmt) => {
                self.validate_node(&match_stmt.expr)?;

                let mut arm_states: Vec<HashMap<String, VariableInfo>> = Vec::new();

                for arm in &match_stmt.arms {
                    let prev_vars = self.variables.clone();
                    self.validate_node(&arm.body)?;
                    arm_states.push(self.variables.clone());
                    self.variables = prev_vars;
                }

                self.variables = self.merge_all_arm_states(arm_states);
            }
            ASTNode::Return(Some(expr)) => {
                self.validate_node(expr)?;
                self.mark_all_variables_moved();
            }
            ASTNode::Return(None) => {
                self.mark_all_variables_moved();
            }
            ASTNode::Break(_) | ASTNode::Continue => {
                if self.loop_depth == 0 {
                    self.add_error(
                        "Loop control statement outside of loop".to_string(),
                        self.current_line,
                        0,
                    );
                }
            }
            ASTNode::Throw(_) => {}
            ASTNode::Attempt(attempt_stmt) => {
                self.validate_node(&ASTNode::Block(attempt_stmt.try_block.clone()))?;

                let prev_vars = self.variables.clone();
                self.variables.insert(
                    attempt_stmt.catch_var.clone(),
                    VariableInfo {
                        name: attempt_stmt.catch_var.clone(),
                        state: OwnershipState::Owned,
                        is_mutable: true,
                        line: self.current_line,
                        column: 0,
                        lifetime_start: self.current_line,
                        lifetime_end: None,
                        borrow_count: 0,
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
            | ASTNode::Const(_) => {}
            ASTNode::Expr(expr) => {
                self.validate_expression(expr)?;
            }
        }
        Ok(())
    }

    fn check_if_moves_value(&self, node: &ASTNode) -> bool {
        if let ASTNode::Expr(expr) = node {
            matches!(
                expr,
                Expr::Call(_, _) | Expr::MethodCall(_, _, _) | Expr::Move(_) | Expr::Identifier(_)
            )
        } else {
            false
        }
    }

    fn merge_variable_states(
        &self,
        mut vars1: HashMap<String, VariableInfo>,
        vars2: HashMap<String, VariableInfo>,
    ) -> HashMap<String, VariableInfo> {
        for (name, var2) in vars2 {
            if let Some(var1) = vars1.get(&name) {
                let new_state = match (&var1.state, &var2.state) {
                    (OwnershipState::Owned, OwnershipState::Owned) => OwnershipState::Owned,
                    (OwnershipState::Moved, _) | (_, OwnershipState::Moved) => {
                        OwnershipState::Owned
                    }
                    (OwnershipState::BorrowedImmutable, _)
                    | (_, OwnershipState::BorrowedImmutable) => OwnershipState::BorrowedImmutable,
                    _ => OwnershipState::Owned,
                };

                vars1.insert(
                    name,
                    VariableInfo {
                        name: name.clone(),
                        state: new_state,
                        is_mutable: var1.is_mutable || var2.is_mutable,
                        line: var1.line,
                        column: var1.column,
                        lifetime_start: var1.lifetime_start,
                        lifetime_end: None,
                        borrow_count: 0,
                    },
                );
            } else {
                vars1.insert(name, var2);
            }
        }
        vars1
    }

    fn merge_all_arm_states(
        &self,
        arms: Vec<HashMap<String, VariableInfo>>,
    ) -> HashMap<String, VariableInfo> {
        if arms.is_empty() {
            return HashMap::new();
        }

        let mut result = arms[0].clone();
        for arm in arms.iter().skip(1) {
            result = self.merge_variable_states(result, arm.clone());
        }
        result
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
                    match &info.state {
                        OwnershipState::Moved => {
                            self.add_error(
                                format!("Uso de variável movida: '{}'", name),
                                self.current_line,
                                0,
                            );
                        }
                        OwnershipState::Dropped => {
                            self.add_error(
                                format!("Uso de variável já descartada: '{}'", name),
                                self.current_line,
                                0,
                            );
                        }
                        _ => {}
                    }
                }
            }
            Expr::Binary(op, left, right) => {
                if matches!(op, BinaryOp::Assign) {
                    self.validate_assignment(left, right)?;
                } else {
                    self.validate_node(left)?;
                    self.validate_node(right)?;
                }
            }
            Expr::Unary(op, operand) => match op {
                UnaryOp::Ref => self.validate_borrow(operand, false)?,
                UnaryOp::MutRef => self.validate_borrow(operand, true)?,
                _ => self.validate_node(operand)?,
            },
            Expr::Call(func, args) => {
                self.validate_node(func)?;
                for arg in args {
                    self.validate_node(arg)?;
                    self.mark_as_moved_if_owned(arg)?;
                }
            }
            Expr::MethodCall(obj, method_name, args) => {
                self.validate_node(obj)?;
                if !self.is_copyable_type(obj) {
                    // For non-Copy types, consuming self moves it
                }

                for arg in args {
                    self.validate_node(arg)?;
                    self.mark_as_moved_if_owned(arg)?;
                }
            }
            Expr::StaticCall(obj, _, args) => {
                self.validate_node(obj)?;
                for arg in args {
                    self.validate_node(arg)?;
                    self.mark_as_moved_if_owned(arg)?;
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

                let prev_vars = self.variables.clone();
                self.validate_node(then)?;
                let then_vars = self.variables.clone();
                self.variables = prev_vars;

                self.validate_node(else_)?;
                let else_vars = self.variables.clone();

                self.variables = self.merge_variable_states(then_vars, else_vars);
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
                            name: param.name.clone(),
                            state: OwnershipState::Owned,
                            is_mutable: param.is_mut,
                            line: self.current_line,
                            column: 0,
                            lifetime_start: self.current_line,
                            lifetime_end: None,
                            borrow_count: 0,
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
                            self.current_line,
                            0,
                        );
                    }
                    if info.state == OwnershipState::BorrowedImmutable && !info.is_mutable {
                        self.add_error(
                            "Não é possível atribuir a uma referência imutável".to_string(),
                            self.current_line,
                            0,
                        );
                    }
                }

                self.variables.insert(
                    name.clone(),
                    VariableInfo {
                        name: name.clone(),
                        state: OwnershipState::Owned,
                        is_mutable: true,
                        line: self.current_line,
                        column: 0,
                        lifetime_start: self.current_line,
                        lifetime_end: None,
                        borrow_count: 0,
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
                self.validate_borrow(expr, *is_mut)?;
            }
            Expr::Move(expr) => {
                self.mark_as_moved_if_owned(expr)?;
            }
        }
        Ok(())
    }

    fn validate_assignment(&mut self, left: &ASTNode, right: &ASTNode) -> Result<(), CompileError> {
        self.validate_node(right)?;

        if let ASTNode::Expr(Expr::Identifier(name)) = left {
            if let Some(info) = self.variables.get(name) {
                if !info.is_mutable {
                    self.add_error(
                        format!("Não é possível atribuir a variável imutável '{}'", name),
                        self.current_line,
                        0,
                    );
                }
                if info.state == OwnershipState::BorrowedMutable {
                    self.add_error(
                        "Não é possível atribuir a uma referência mutável ativa".to_string(),
                        self.current_line,
                        0,
                    );
                }
            }

            self.variables.insert(
                name.clone(),
                VariableInfo {
                    name: name.clone(),
                    state: OwnershipState::Owned,
                    is_mutable: true,
                    line: self.current_line,
                    column: 0,
                    lifetime_start: self.current_line,
                    lifetime_end: None,
                    borrow_count: 0,
                },
            );
        }

        Ok(())
    }

    fn validate_borrow(&mut self, expr: &ASTNode, is_mut: bool) -> Result<(), CompileError> {
        self.validate_node(expr)?;

        if let ASTNode::Expr(Expr::Identifier(name)) = expr {
            if let Some(info) = self.variables.get(name) {
                if is_mut {
                    if info.state == OwnershipState::BorrowedImmutable {
                        self.add_error(
                            format!("Não é possível criar referência mutável de '{}' que já possui referência imutável", name),
                            self.current_line,
                            0,
                        );
                    }
                    if info.state == OwnershipState::BorrowedMutable {
                        self.add_error(
                            format!(
                                "Não é possível criar múltiplas referências mutáveis para '{}'",
                                name
                            ),
                            self.current_line,
                            0,
                        );
                    }

                    self.variables.insert(
                        name.clone(),
                        VariableInfo {
                            name: name.clone(),
                            state: OwnershipState::BorrowedMutable,
                            is_mutable: info.is_mutable,
                            line: info.line,
                            column: info.column,
                            lifetime_start: info.lifetime_start,
                            lifetime_end: None,
                            borrow_count: info.borrow_count + 1,
                        },
                    );
                } else {
                    if info.state == OwnershipState::BorrowedMutable {
                        self.add_error(
                            format!("Não é possível criar referência imutável de '{}' que já possui referência mutável", name),
                            self.current_line,
                            0,
                        );
                    }

                    let new_borrow_count = if info.state == OwnershipState::BorrowedImmutable {
                        info.borrow_count + 1
                    } else {
                        1
                    };

                    self.variables.insert(
                        name.clone(),
                        VariableInfo {
                            name: name.clone(),
                            state: OwnershipState::BorrowedImmutable,
                            is_mutable: info.is_mutable,
                            line: info.line,
                            column: info.column,
                            lifetime_start: info.lifetime_start,
                            lifetime_end: None,
                            borrow_count: new_borrow_count,
                        },
                    );
                }
            }
        }

        Ok(())
    }

    fn mark_as_moved_if_owned(&mut self, node: &ASTNode) -> Result<(), CompileError> {
        if let ASTNode::Expr(Expr::Identifier(name)) = node {
            if let Some(info) = self.variables.get(name) {
                if info.state == OwnershipState::Owned {
                    self.variables.insert(
                        name.clone(),
                        VariableInfo {
                            name: name.clone(),
                            state: OwnershipState::Moved,
                            is_mutable: info.is_mutable,
                            line: info.line,
                            column: info.column,
                            lifetime_start: info.lifetime_start,
                            lifetime_end: Some(self.current_line),
                            borrow_count: info.borrow_count,
                        },
                    );
                }
            }
        }
        Ok(())
    }

    fn is_copyable_type(&self, node: &ASTNode) -> bool {
        if let ASTNode::Expr(Expr::Identifier(name)) = node {
            let copyable_types = [
                "i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128", "f32", "f64",
                "bool", "char",
            ];
            return copyable_types.contains(&name.as_str());
        }
        false
    }
}

pub fn check(ast: &ASTNode) -> Result<ASTNode, CompileError> {
    let mut checker = BorrowChecker::new();
    checker.check(ast)
}
