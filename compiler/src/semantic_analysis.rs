//! Módulo de Análise Semântica Completa
//!
//! Resolução de nomes, validação de escopo e verificação semântica

use crate::ast::*;
use crate::CompileError;
use std::collections::HashMap;

#[derive(Clone)]
pub struct Scope {
    pub parent: Option<usize>,
    pub symbols: HashMap<String, Symbol>,
}

impl Scope {
    pub fn new(parent: Option<usize>) -> Self {
        Self {
            parent,
            symbols: HashMap::new(),
        }
    }

    pub fn define(&mut self, name: String, symbol: Symbol) {
        self.symbols.insert(name, symbol);
    }

    pub fn lookup(&self, name: &str) -> Option<&Symbol> {
        self.symbols.get(name)
    }
}

#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub symbol_type: Option<Type>,
    pub visibility: Visibility,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SymbolKind {
    Variable,
    Global,
    Function,
    Entity,
    Struct,
    Enum,
    Contract,
    Trait,
    Field,
    Param,
    Constant,
    Module,
    EnumVariant,
    SelfParameter,
}

pub struct SemanticAnalyzer {
    scopes: Vec<Scope>,
    current_scope: usize,
    errors: Vec<CompileError>,
    struct_fields: HashMap<String, Vec<(String, Type, Visibility)>>,
    enum_variants: HashMap<String, Vec<(String, Vec<Type>)>>,
    function_signatures: HashMap<String, (Vec<(String, Type)>, Option<Type>)>,
    this_type: Option<String>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        let mut global_scope = Scope::new(None);

        let primitive_types = [
            "i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128", "f32", "f64",
            "bool", "char", "str", "String",
        ];
        for t in primitive_types {
            global_scope.define(
                t.to_string(),
                Symbol {
                    name: t.to_string(),
                    kind: SymbolKind::Struct,
                    symbol_type: Some(Type::Named(t.to_string())),
                    visibility: Visibility::Public,
                },
            );
        }

        global_scope.define(
            "println".to_string(),
            Symbol {
                name: "println".to_string(),
                kind: SymbolKind::Function,
                symbol_type: Some(Type::Function(
                    Box::new(Type::Void),
                    vec![Type::Named("str".to_string())],
                )),
                visibility: Visibility::Public,
            },
        );

        Self {
            scopes: vec![global_scope],
            current_scope: 0,
            errors: Vec::new(),
            struct_fields: HashMap::new(),
            enum_variants: HashMap::new(),
            function_signatures: HashMap::new(),
            this_type: None,
        }
    }

    pub fn analyze(&mut self, ast: &ASTNode) -> Result<ASTNode, CompileError> {
        self.collect_declarations(ast)?;
        self.validate_node(ast)?;

        if !self.errors.is_empty() {
            return Err(self.errors.remove(0));
        }

        Ok(ast.clone())
    }

    fn collect_declarations(&mut self, node: &ASTNode) -> Result<(), CompileError> {
        match node {
            ASTNode::Program(decls) => {
                for decl in decls {
                    self.collect_declarations(decl)?;
                }
            }
            ASTNode::Module(module) => {
                self.define_symbol(
                    module.name.clone(),
                    SymbolKind::Module,
                    None,
                    Visibility::Public,
                );

                self.enter_scope();
                for item in &module.items {
                    self.collect_declarations(item)?;
                }
                self.exit_scope();
            }
            ASTNode::Struct(decl) => {
                let fields: Vec<(String, Type, Visibility)> = decl
                    .fields
                    .iter()
                    .map(|f| (f.name.clone(), f.field_type.clone(), f.vis.clone()))
                    .collect();
                self.struct_fields.insert(decl.name.clone(), fields);

                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Struct,
                    Some(Type::Named(decl.name.clone())),
                    decl.vis.clone(),
                );
            }
            ASTNode::Entity(decl) => {
                let mut fields: Vec<(String, Type, Visibility)> = Vec::new();

                if let Some(ref parent_name) = decl.parent {
                    if let Some(parent_fields) = self.struct_fields.get(parent_name) {
                        fields.extend(parent_fields.clone());
                    }
                }

                for field in &decl.fields {
                    fields.push((
                        field.name.clone(),
                        field.field_type.clone(),
                        field.vis.clone(),
                    ));
                }

                self.struct_fields.insert(decl.name.clone(), fields);

                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Entity,
                    Some(Type::Named(decl.name.clone())),
                    decl.vis.clone(),
                );
            }
            ASTNode::Enum(decl) => {
                let variants: Vec<(String, Vec<Type>)> = decl
                    .variants
                    .iter()
                    .map(|v| (v.name.clone(), v.data.clone()))
                    .collect();
                self.enum_variants.insert(decl.name.clone(), variants);

                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Enum,
                    Some(Type::Enum(decl.name.clone())),
                    decl.vis.clone(),
                );
            }
            ASTNode::Contract(decl) => {
                // Validate parent contracts exist
                for parent in &decl.parent_contracts {
                    if !self.lookup_symbol(parent) {
                        self.errors.push(CompileError {
                            message: format!("Parent contract '{}' not found", parent),
                            line: 0,
                            column: 0,
                            filename: String::new(),
                        });
                    }
                }

                // Register contract methods
                for method in &decl.methods {
                    self.define_symbol(
                        format!("{}::{}", decl.name, method.name),
                        SymbolKind::Function,
                        method.return_type.clone(),
                        method.vis.clone(),
                    );
                }

                // Register default implementations
                for default_method in &decl.default_implementations {
                    self.define_symbol(
                        format!("{}::{} (default)", decl.name, default_method.name),
                        SymbolKind::Function,
                        default_method.return_type.clone(),
                        default_method.vis.clone(),
                    );
                }

                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Contract,
                    Some(Type::Contract(decl.name.clone())),
                    Visibility::Public,
                );
            }
            ASTNode::Trait(decl) => {
                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Trait,
                    None,
                    Visibility::Public,
                );
            }
            ASTNode::Impl(decl) => {
                self.define_symbol(
                    format!("impl_{}", decl.target_type),
                    SymbolKind::Trait,
                    None,
                    Visibility::Public,
                );
            }
            ASTNode::Function(decl) => {
                let params: Vec<(String, Type)> = decl
                    .params
                    .iter()
                    .map(|p| (p.name.clone(), p.param_type.clone()))
                    .collect();
                self.function_signatures
                    .insert(decl.name.clone(), (params, decl.return_type.clone()));

                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Function,
                    decl.return_type.clone(),
                    decl.vis.clone(),
                );
            }
            ASTNode::Const(decl) => {
                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Constant,
                    Some(decl.const_type.clone()),
                    decl.vis.clone(),
                );
            }
            ASTNode::Static(decl) => {
                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Global,
                    Some(decl.var_type.clone()),
                    decl.vis.clone(),
                );
            }
            _ => {}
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
                self.enter_scope();

                for param in &func.params {
                    let kind = if param.name == "self" {
                        SymbolKind::SelfParameter
                    } else {
                        SymbolKind::Param
                    };
                    self.define_symbol(
                        param.name.clone(),
                        kind,
                        Some(param.param_type.clone()),
                        Visibility::Private,
                    );
                }

                if let Some(body) = &func.body {
                    self.validate_node(&ASTNode::Block(body.clone()))?;
                }

                self.exit_scope();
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
                self.validate_node(value)?;

                // Allow shadowing - just redefine the variable in the current scope
                // This allows: let x = 10; let x = 20; (same scope shadowing)
                self.define_symbol(
                    name.clone(),
                    SymbolKind::Variable,
                    var_type.clone(),
                    Visibility::Private,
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
                self.validate_node(&ASTNode::Block(while_stmt.body.clone()))?;
            }
            ASTNode::Loop(loop_stmt) => {
                self.validate_node(&ASTNode::Block(loop_stmt.body.clone()))?;
            }
            ASTNode::For(for_stmt) => {
                self.enter_scope();
                self.validate_node(&for_stmt.iter)?;
                self.define_symbol(
                    for_stmt.var.clone(),
                    SymbolKind::Variable,
                    None,
                    Visibility::Private,
                );
                self.validate_node(&ASTNode::Block(for_stmt.body.clone()))?;
                self.exit_scope();
            }
            ASTNode::Match(match_stmt) => {
                self.validate_node(&match_stmt.expr)?;
                for arm in &match_stmt.arms {
                    self.enter_scope();
                    self.validate_node(&arm.body)?;
                    self.exit_scope();
                }
            }
            ASTNode::Return(expr) => {
                if let Some(e) = expr {
                    self.validate_node(e)?;
                }
            }
            ASTNode::Break(expr) => {
                if let Some(e) = expr {
                    self.validate_node(e)?;
                }
            }
            ASTNode::Continue => {}
            ASTNode::Throw(expr) => {
                self.validate_node(expr)?;
            }
            ASTNode::Attempt(attempt_stmt) => {
                self.validate_node(&ASTNode::Block(attempt_stmt.try_block.clone()))?;
                self.enter_scope();
                self.define_symbol(
                    attempt_stmt.catch_var.clone(),
                    SymbolKind::Variable,
                    attempt_stmt.catch_type.clone(),
                    Visibility::Private,
                );
                self.validate_node(&ASTNode::Block(attempt_stmt.recover_block.clone()))?;
                self.exit_scope();
            }
            ASTNode::Module(module) => {
                self.enter_scope();
                for item in &module.items {
                    self.validate_node(item)?;
                }
                self.exit_scope();
            }
            ASTNode::Entity(decl) => {
                let prev_this = self.this_type.clone();
                self.this_type = Some(decl.name.clone());

                self.enter_scope();
                self.define_symbol(
                    "self".to_string(),
                    SymbolKind::SelfParameter,
                    Some(Type::Named(decl.name.clone())),
                    Visibility::Private,
                );

                for field in &decl.fields {
                    self.define_symbol(
                        field.name.clone(),
                        SymbolKind::Field,
                        Some(field.field_type.clone()),
                        field.vis.clone(),
                    );
                }

                for method in &decl.methods {
                    self.validate_node(&ASTNode::Function(method.clone()))?;
                }

                self.exit_scope();
                self.this_type = prev_this;
            }
            ASTNode::Struct(_) | ASTNode::Contract(_) | ASTNode::Trait(_) => {}
            ASTNode::Impl(decl) => {
                let type_name = match &decl.target_type {
                    Type::Named(name) => name.clone(),
                    _ => "unknown".to_string(),
                };
                let prev_this = self.this_type.clone();
                self.this_type = Some(type_name.clone());

                self.enter_scope();
                self.define_symbol(
                    "self".to_string(),
                    SymbolKind::SelfParameter,
                    Some(Type::Named(type_name)),
                    Visibility::Private,
                );

                for method in &decl.methods {
                    self.validate_node(&ASTNode::Function(method.clone()))?;
                }

                self.exit_scope();
                self.this_type = prev_this;
            }
            ASTNode::Expr(expr) => {
                self.validate_expression(expr)?;
            }
            ASTNode::Use(_) | ASTNode::Const(_) | ASTNode::Enum(_) => {}
            ASTNode::Static(decl) => {
                self.validate_node(&decl.value)?;
                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Global,
                    Some(decl.var_type.clone()),
                    decl.vis.clone(),
                );
            }
        }
        Ok(())
    }

    fn validate_expression(&mut self, expr: &Expr) -> Result<(), CompileError> {
        match expr {
            Expr::Literal(_) => {}
            Expr::Identifier(name) => {
                if !self.lookup_symbol(name) {
                    self.errors.push(CompileError {
                        message: format!("Identificador '{}' não encontrado", name),
                        line: 0,
                        column: 0,
                        filename: String::new(),
                    });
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
            Expr::Index(obj, index) => {
                self.validate_node(obj)?;
                self.validate_node(index)?;
            }
            Expr::FieldAccess(obj, field_name) => {
                self.validate_node(obj)?;
                // Validate that the field exists in the struct
                if let ASTNode::Expr(Expr::Identifier(type_name)) = obj.as_ref() {
                    if let Some(fields) = self.struct_fields.get(type_name) {
                        let field_exists = fields.iter().any(|(name, _, _)| name == field_name);
                        if !field_exists {
                            self.errors.push(CompileError {
                                message: format!(
                                    "Struct '{}' has no field '{}'",
                                    type_name, field_name
                                ),
                                line: 0,
                                column: 0,
                                filename: String::new(),
                            });
                        }
                    }
                }
            }
            Expr::MethodCall(obj, _method_name, args) => {
                self.validate_node(obj)?;
                // Validate method call
                if let ASTNode::Expr(Expr::Identifier(_type_name)) = obj.as_ref() {
                    // For now, method validation is basic
                    // In a full implementation, we'd check contract/trait implementations
                }
                for arg in args {
                    self.validate_node(arg)?;
                }
            }
            Expr::StaticCall(obj, _type_name, args) => {
                self.validate_node(obj)?;
                // Validate static method call
                for arg in args {
                    self.validate_node(arg)?;
                }
            }
            Expr::Closure(closure) => {
                self.enter_scope();
                for param in &closure.params {
                    self.define_symbol(
                        param.name.clone(),
                        SymbolKind::Param,
                        Some(param.param_type.clone()),
                        Visibility::Private,
                    );
                }
                self.validate_node(&ASTNode::Block(closure.body.clone()))?;
                self.exit_scope();
            }
            Expr::Block(block) => {
                self.validate_node(&ASTNode::Block(block.clone()))?;
            }
            Expr::ArrayLiteral(elements) => {
                for elem in elements {
                    self.validate_node(elem)?;
                }
            }
            Expr::Tuple(elements) => {
                for elem in elements {
                    self.validate_node(elem)?;
                }
            }
            Expr::Cast(expr, _) => {
                self.validate_node(expr)?;
            }
            Expr::TypeAnnotation(expr, _) => {
                self.validate_node(expr)?;
            }
            Expr::Assignment(_, value) => {
                self.validate_node(value)?;
            }
            Expr::CompoundAssignment(_, left, right) => {
                self.validate_node(left)?;
                self.validate_node(right)?;
            }
            Expr::StructLiteral(name, fields) => {
                let type_name = if name == "Self" {
                    self.this_type.clone().unwrap_or_else(|| name.clone())
                } else {
                    name.clone()
                };

                let is_valid = if name == "Self" {
                    self.this_type.is_some()
                } else {
                    self.struct_fields.contains_key(name)
                        || self.this_type.as_ref().map_or(false, |t| t == name)
                };

                if !is_valid {
                    self.errors.push(CompileError {
                        message: format!("Struct '{}' não encontrado", name),
                        line: 0,
                        column: 0,
                        filename: String::new(),
                    });
                } else if let Some(struct_fields) = self.struct_fields.get(&type_name) {
                    // Validate that all fields in the literal exist in the struct
                    for field in fields {
                        let field_exists = struct_fields.iter().any(|(n, _, _)| n == &field.name);
                        if !field_exists {
                            self.errors.push(CompileError {
                                message: format!(
                                    "Struct '{}' não tem campo '{}'",
                                    type_name, field.name
                                ),
                                line: 0,
                                column: 0,
                                filename: String::new(),
                            });
                        }
                    }
                }
                for field in fields {
                    self.validate_node(&field.value)?;
                }
            }
            Expr::EnumVariant(name, _variant, args) => {
                if !self.enum_variants.contains_key(name) {
                    self.errors.push(CompileError {
                        message: format!("Enum '{}' não encontrado", name),
                        line: 0,
                        column: 0,
                        filename: String::new(),
                    });
                }
                for arg in args {
                    self.validate_node(arg)?;
                }
            }
            Expr::TupleIndex(obj, _) => {
                self.validate_node(obj)?;
            }
            Expr::Range(start, end, _) => {
                if let Some(s) = start {
                    self.validate_node(&s)?;
                }
                if let Some(e) = end {
                    self.validate_node(&e)?;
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
            Expr::Borrow(expr, _) => {
                self.validate_node(expr)?;
            }
            Expr::Move(expr) => {
                self.validate_node(expr)?;
            }
            Expr::Ternary(cond, then, else_) => {
                self.validate_node(cond)?;
                self.validate_node(then)?;
                self.validate_node(else_)?;
            }
        }
        Ok(())
    }

    fn enter_scope(&mut self) {
        let new_scope = Scope::new(Some(self.current_scope));
        self.scopes.push(new_scope);
        self.current_scope = self.scopes.len() - 1;
    }

    fn exit_scope(&mut self) {
        if let Some(parent) = self.scopes[self.current_scope].parent {
            self.current_scope = parent;
        }
    }

    fn define_symbol(
        &mut self,
        name: String,
        kind: SymbolKind,
        symbol_type: Option<Type>,
        visibility: Visibility,
    ) {
        let symbol = Symbol {
            name: name.clone(),
            kind,
            symbol_type,
            visibility,
        };

        if self.current_scope < self.scopes.len() {
            self.scopes[self.current_scope].define(name, symbol);
        }
    }

    fn lookup_symbol(&self, name: &str) -> bool {
        // Always check global scope (scope 0) first
        if self.scopes[0].symbols.contains_key(name) {
            return true;
        }

        let mut scope_idx = self.current_scope;

        while scope_idx < self.scopes.len() {
            if self.scopes[scope_idx].symbols.contains_key(name) {
                return true;
            }

            if let Some(parent) = self.scopes[scope_idx].parent {
                scope_idx = parent;
            } else {
                break;
            }
        }

        false
    }
}

pub fn analyze(ast: &ASTNode) -> Result<ASTNode, CompileError> {
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze(ast)
}
