//! Módulo de Verificação de Tipos
//!
//! Verificação completa de tipos, inferência e unificação

use crate::ast::*;
use crate::CompileError;
use std::collections::HashMap;

pub struct TypeChecker {
    errors: Vec<CompileError>,
    symbol_types: HashMap<String, Type>,
    current_function_return: Option<Type>,
    expected_return_type: Option<Type>,
}

impl TypeChecker {
    pub fn new() -> Self {
        let mut symbol_types = HashMap::new();

        symbol_types.insert("i8".to_string(), Type::Int8);
        symbol_types.insert("i16".to_string(), Type::Int16);
        symbol_types.insert("i32".to_string(), Type::Int32);
        symbol_types.insert("i64".to_string(), Type::Int64);
        symbol_types.insert("i128".to_string(), Type::Int128);
        symbol_types.insert("u8".to_string(), Type::UInt8);
        symbol_types.insert("u16".to_string(), Type::UInt16);
        symbol_types.insert("u32".to_string(), Type::UInt32);
        symbol_types.insert("u64".to_string(), Type::UInt64);
        symbol_types.insert("u128".to_string(), Type::UInt128);
        symbol_types.insert("f32".to_string(), Type::Float32);
        symbol_types.insert("f64".to_string(), Type::Float64);
        symbol_types.insert("bool".to_string(), Type::Bool);
        symbol_types.insert("char".to_string(), Type::Char);
        symbol_types.insert("str".to_string(), Type::Str);
        symbol_types.insert("String".to_string(), Type::String);
        symbol_types.insert("void".to_string(), Type::Void);

        Self {
            errors: Vec::new(),
            symbol_types,
            current_function_return: None,
            expected_return_type: None,
        }
    }

    pub fn check(&mut self, ast: &ASTNode) -> Result<ASTNode, CompileError> {
        self.validate_node(ast)?;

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

    fn get_node_type(&mut self, node: &ASTNode) -> Type {
        match node {
            ASTNode::Expr(expr) => self.get_expr_type(expr),
            ASTNode::Let {
                name,
                value: _,
                var_type,
                is_mut: _,
            } => var_type
                .clone()
                .unwrap_or_else(|| self.symbol_types.get(name).cloned().unwrap_or(Type::Void)),
            ASTNode::Return(Some(expr)) => self.get_node_type(expr),
            _ => Type::Void,
        }
    }

    fn get_expr_type(&mut self, expr: &Expr) -> Type {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(_) => Type::Int64,
                Literal::Float(_) => Type::Float64,
                Literal::Bool(_) => Type::Bool,
                Literal::Char(_) => Type::Char,
                Literal::Str(_) => Type::String,
                Literal::Null => Type::Str,
            },
            Expr::Identifier(name) => self
                .symbol_types
                .get(name)
                .cloned()
                .unwrap_or(Type::Named(name.clone())),
            Expr::Binary(_, left, right) => {
                let left_type = self.get_node_type(left);
                let right_type = self.get_node_type(right);
                if left_type == Type::Float64 || right_type == Type::Float64 {
                    Type::Float64
                } else if left_type == Type::Float32 || right_type == Type::Float32 {
                    Type::Float32
                } else {
                    Type::Int64
                }
            }
            Expr::Unary(op, operand) => {
                let operand_type = self.get_node_type(operand);
                match op {
                    UnaryOp::Neg => operand_type,
                    UnaryOp::Not => Type::Bool,
                    _ => operand_type,
                }
            }
            Expr::Call(_, _) => Type::Void,
            Expr::MethodCall(_, _, _) => Type::Void,
            Expr::FieldAccess(_, _) => Type::Void,
            Expr::Index(_, _) => Type::Void,
            Expr::Ternary(_, then, _) => {
                let then_type = self.get_node_type(then);
                then_type
            }
            Expr::Cast(_, to_type) => to_type.clone(),
            Expr::TypeAnnotation(_, annotated_type) => annotated_type.clone(),
            Expr::Closure(closure) => closure.return_type.clone().unwrap_or(Type::Void),
            Expr::Block(block) => {
                let mut last_type = Type::Void;
                for stmt in &block.stmts {
                    if let Some(lt) = self.get_node_optional_type(stmt) {
                        last_type = lt;
                    }
                }
                last_type
            }
            Expr::ArrayLiteral(elems) => {
                if let Some(first) = elems.first() {
                    let elem_type = self.get_node_type(first);
                    Type::Array(Box::new(elem_type), Some(elems.len()))
                } else {
                    Type::Array(Box::new(Type::Void), None)
                }
            }
            Expr::Tuple(elems) => {
                let types: Vec<Type> = elems.iter().map(|e| self.get_node_type(e)).collect();
                Type::Tuple(types)
            }
            Expr::TupleIndex(obj, _) => self.get_node_type(obj),
            Expr::Assignment(_, _) => Type::Void,
            Expr::CompoundAssignment(_, _, _) => Type::Void,
            Expr::StructLiteral(name, _) => Type::Named(name.clone()),
            Expr::EnumVariant(name, variant, _) => Type::Named(format!("{}::{}", name, variant)),
            Expr::Range(_, _, _) => Type::Void,
            Expr::Slice(_, _, _) => Type::Slice(Box::new(Type::Void)),
            Expr::Spawn(_) => Type::Void,
            Expr::Await(_) => Type::Void,
            Expr::Try(_, _, _) => Type::Void,
            Expr::Throw(_) => Type::Never,
            Expr::Borrow(_, _) => Type::Reference(Box::new(Type::Void)),
            Expr::Move(_) => Type::Void,
        }
    }

    fn get_node_optional_type(&mut self, node: &ASTNode) -> Option<Type> {
        Some(self.get_node_type(node))
    }

    fn validate_node(&mut self, node: &ASTNode) -> Result<(), CompileError> {
        match node {
            ASTNode::Program(decls) => {
                for decl in decls {
                    self.validate_node(decl)?;
                }
            }
            ASTNode::Function(func) => {
                let prev_return = self.expected_return_type.clone();
                self.expected_return_type = func.return_type.clone();

                if let Some(body) = &func.body {
                    self.validate_node(&ASTNode::Block(body.clone()))?;
                }

                self.expected_return_type = prev_return;
            }
            ASTNode::Block(block) => {
                for stmt in &block.stmts {
                    self.validate_node(stmt)?;
                }
            }
            ASTNode::Let {
                name,
                value,
                var_type,
                is_mut: _,
            } => {
                let expr_type = self.get_node_type(value);

                if let Some(declared) = var_type {
                    if !self.types_compatible(declared, &expr_type) {
                        self.add_error(
                            format!(
                                "Tipo incompatível: esperado {}, encontrado {}",
                                declared, expr_type
                            ),
                            0,
                            0,
                        );
                    }
                    self.symbol_types.insert(name.clone(), declared.clone());
                } else {
                    self.symbol_types.insert(name.clone(), expr_type);
                }
            }
            ASTNode::If(if_stmt) => {
                let cond_type = self.get_node_type(&if_stmt.condition);
                if cond_type != Type::Bool {
                    self.add_error("Condição de if deve ser bool".to_string(), 0, 0);
                }
                self.validate_node(&ASTNode::Block(if_stmt.then_block.clone()))?;
                if let Some(else_block) = &if_stmt.else_block {
                    self.validate_node(else_block)?;
                }
            }
            ASTNode::While(while_stmt) => {
                let cond_type = self.get_node_type(&while_stmt.condition);
                if cond_type != Type::Bool {
                    self.add_error("Condição de while deve ser bool".to_string(), 0, 0);
                }
                self.validate_node(&ASTNode::Block(while_stmt.body.clone()))?;
            }
            ASTNode::Loop(loop_stmt) => {
                self.validate_node(&ASTNode::Block(loop_stmt.body.clone()))?;
            }
            ASTNode::For(for_stmt) => {
                self.validate_node(&for_stmt.iter)?;
                self.validate_node(&ASTNode::Block(for_stmt.body.clone()))?;
            }
            ASTNode::Match(match_stmt) => {
                self.get_node_type(&match_stmt.expr);
                for arm in &match_stmt.arms {
                    self.validate_node(&arm.body)?;
                }
            }
            ASTNode::Return(expr) => {
                if let Some(e) = expr {
                    let expr_type = self.get_node_type(e);
                    if let Some(expected) = &self.expected_return_type {
                        if !self.types_compatible(expected, &expr_type) {
                            self.add_error(
                                format!(
                                    "Tipo de retorno incompatível: esperado {}, encontrado {}",
                                    expected, expr_type
                                ),
                                0,
                                0,
                            );
                        }
                    }
                } else if let Some(expected) = &self.expected_return_type {
                    if *expected != Type::Void {
                        self.add_error(
                            format!("Esperado retorno de tipo {}, encontrado void", expected),
                            0,
                            0,
                        );
                    }
                }
            }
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
                self.get_expr_type(expr);
            }
        }
        Ok(())
    }

    fn types_compatible(&self, expected: &Type, found: &Type) -> bool {
        match (expected, found) {
            (Type::Int8, Type::Int8) => true,
            (Type::Int16, Type::Int16) => true,
            (Type::Int32, Type::Int32) => true,
            (Type::Int64, Type::Int64) => true,
            (Type::Int128, Type::Int128) => true,
            (Type::UInt8, Type::UInt8) => true,
            (Type::UInt16, Type::UInt16) => true,
            (Type::UInt32, Type::UInt32) => true,
            (Type::UInt64, Type::UInt64) => true,
            (Type::UInt128, Type::UInt128) => true,
            (Type::Float32, Type::Float32) => true,
            (Type::Float64, Type::Float64) => true,
            (Type::Bool, Type::Bool) => true,
            (Type::Char, Type::Char) => true,
            (Type::Str, Type::Str) => true,
            (Type::String, Type::String) => true,
            (Type::Void, Type::Void) => true,
            (Type::Never, _) => true,
            (_, Type::Never) => true,
            (Type::Named(n1), Type::Named(n2)) => n1 == n2,
            _ => false,
        }
    }
}

pub fn check(ast: &ASTNode) -> Result<ASTNode, CompileError> {
    let mut checker = TypeChecker::new();
    checker.check(ast)
}
