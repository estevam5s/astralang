//! Módulo de Análise Semântica Completa
//!
//! Resolve nomes, verifica escopos, valida declarações e faz análise contextual

use crate::ast::*;
use crate::CompileError;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Scope {
    pub parent: Option<usize>,
    pub symbols: HashMap<String, Symbol>,
    pub scope_type: ScopeType,
}

#[derive(Clone, Debug)]
pub enum ScopeType {
    Global,
    Function,
    Block,
    Struct,
    Enum,
}

#[derive(Clone, Debug)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub symbol_type: Type,
    pub visibility: Visibility,
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SymbolKind {
    Variable,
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
}

pub struct SemanticAnalyzer {
    scopes: Vec<Scope>,
    current_scope: usize,
    errors: Vec<CompileError>,
    entity_fields: HashMap<String, Vec<(String, Type)>>,
    enum_variants: HashMap<String, Vec<(String, Vec<Type>)>>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        let mut global_scope = Scope {
            parent: None,
            symbols: HashMap::new(),
            scope_type: ScopeType::Global,
        };

        // Add built-in types
        for (name, t) in builtin_types() {
            global_scope.symbols.insert(
                name.to_string(),
                Symbol {
                    name: name.to_string(),
                    kind: SymbolKind::Variable,
                    symbol_type: t,
                    visibility: Visibility::Public,
                    line: 0,
                    column: 0,
                },
            );
        }

        Self {
            scopes: vec![global_scope],
            current_scope: 0,
            errors: Vec::new(),
            entity_fields: HashMap::new(),
            enum_variants: HashMap::new(),
        }
    }

    pub fn analyze(&mut self, ast: &ASTNode) -> Result<ASTNode, CompileError> {
        match ast {
            ASTNode::Program(decls) => {
                // First pass: collect all top-level declarations
                self.collect_declarations(decls)?;

                // Second pass: analyze definitions
                self.analyze_declarations(decls)?;

                Ok(ast.clone())
            }
            _ => {
                self.analyze_node(ast)?;
                if !self.errors.is_empty() {
                    return Err(self.errors[0].clone());
                }
                Ok(ast.clone())
            }
        }
    }

    fn collect_declarations(&mut self, declarations: &[ASTNode]) -> Result<(), CompileError> {
        for decl in declarations {
            match decl {
                ASTNode::Function(func) => {
                    let symbol_type = Type::Function(
                        Box::new(func.return_type.clone().unwrap_or(Type::Void)),
                        func.params.iter().map(|p| p.param_type.clone()).collect(),
                    );
                    self.add_symbol(
                        &func.name,
                        SymbolKind::Function,
                        symbol_type,
                        Visibility::Public,
                        func.body.is_some(),
                    )?;
                }
                ASTNode::Entity(entity) => {
                    // Collect entity fields
                    let fields: Vec<(String, Type)> = entity
                        .fields
                        .iter()
                        .map(|f| (f.name.clone(), f.field_type.clone()))
                        .collect();
                    self.entity_fields.insert(entity.name.clone(), fields);

                    self.add_symbol(
                        &entity.name,
                        SymbolKind::Entity,
                        Type::Named(entity.name.clone()),
                        entity.vis,
                        true,
                    )?;
                }
                ASTNode::Struct(st) => {
                    let fields: Vec<(String, Type)> = st
                        .fields
                        .iter()
                        .map(|f| (f.name.clone(), f.field_type.clone()))
                        .collect();
                    self.entity_fields.insert(st.name.clone(), fields);

                    self.add_symbol(
                        &st.name,
                        SymbolKind::Struct,
                        Type::Named(st.name.clone()),
                        st.vis,
                        true,
                    )?;
                }
                ASTNode::Enum(e) => {
                    let variants: Vec<(String, Vec<Type>)> = e
                        .variants
                        .iter()
                        .map(|v| (v.name.clone(), v.data.clone()))
                        .collect();
                    self.enum_variants.insert(e.name.clone(), variants);

                    self.add_symbol(
                        &e.name,
                        SymbolKind::Enum,
                        Type::Named(e.name.clone()),
                        e.vis,
                        true,
                    )?;
                }
                ASTNode::Const(c) => {
                    self.add_symbol(
                        &c.name,
                        SymbolKind::Constant,
                        c.const_type.clone(),
                        c.vis,
                        true,
                    )?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn analyze_declarations(&mut self, declarations: &[ASTNode]) -> Result<(), CompileError> {
        for decl in declarations {
            self.analyze_node(decl)?;
        }
        Ok(())
    }

    fn analyze_node(&mut self, node: &ASTNode) -> Result<(), CompileError> {
        match node {
            ASTNode::Function(func) => {
                // Create function scope
                self.push_scope(ScopeType::Function);

                // Add parameters to scope
                for param in &func.params {
                    self.add_symbol(
                        &param.name,
                        SymbolKind::Param,
                        param.param_type.clone(),
                        Visibility::Public,
                        true,
                    )?;
                }

                // Analyze body if present
                if let Some(body) = &func.body {
                    self.analyze_block(body)?;
                }

                self.pop_scope();
            }
            ASTNode::Block(block) => {
                self.analyze_block(block)?;
            }
            ASTNode::If(if_stmt) => {
                self.analyze_node(&if_stmt.condition)?;
                self.analyze_block(&if_stmt.then_block)?;
                if let Some(else_block) = &if_stmt.else_block {
                    self.analyze_node(else_block)?;
                }
            }
            ASTNode::While(while_stmt) => {
                self.analyze_node(&while_stmt.condition)?;
                self.analyze_block(&while_stmt.body)?;
            }
            ASTNode::Loop(loop_stmt) => {
                self.analyze_block(&loop_stmt.body)?;
            }
            ASTNode::For(for_stmt) => {
                self.push_scope(ScopeType::Block);
                self.add_symbol(
                    &for_stmt.var,
                    SymbolKind::Variable,
                    Type::Int32,
                    Visibility::Private,
                    true,
                )?;
                self.analyze_node(&for_stmt.iter)?;
                self.analyze_block(&for_stmt.body)?;
                self.pop_scope();
            }
            ASTNode::Return(expr) => {
                if let Some(e) = expr {
                    self.analyze_node(e)?;
                }
            }
            ASTNode::Let {
                name,
                value,
                var_type,
                is_mut: _,
            } => {
                self.analyze_node(value)?;
                let symbol_type = var_type.clone().unwrap_or(Type::Int32);
                self.add_symbol(
                    name,
                    SymbolKind::Variable,
                    symbol_type,
                    Visibility::Private,
                    true,
                )?;
            }
            ASTNode::Expr(expr) => {
                self.analyze_expression(expr)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn analyze_block(&mut self, block: &Block) -> Result<(), CompileError> {
        self.push_scope(ScopeType::Block);
        for stmt in &block.stmts {
            self.analyze_node(stmt)?;
        }
        self.pop_scope();
        Ok(())
    }

    fn analyze_expression(&mut self, expr: &Expr) -> Result<(), CompileError> {
        match expr {
            Expr::Identifier(name) => {
                if !self.lookup_symbol(name) {
                    self.errors.push(CompileError {
                        message: format!("Identificador não definido: {}", name),
                        line: 0,
                        column: 0,
                        filename: String::new(),
                    });
                }
            }
            Expr::Binary(_, left, right) => {
                self.analyze_expression(left)?;
                self.analyze_expression(right)?;
            }
            Expr::Unary(_, operand) => {
                self.analyze_expression(operand)?;
            }
            Expr::Call(callee, args) => {
                self.analyze_expression(callee)?;
                for arg in args {
                    self.analyze_expression(arg)?;
                }
            }
            Expr::MethodCall(target, _, args) => {
                self.analyze_expression(target)?;
                for arg in args {
                    self.analyze_expression(arg)?;
                }
            }
            Expr::FieldAccess(target, _) => {
                self.analyze_expression(target)?;
            }
            Expr::Index(target, index) => {
                self.analyze_expression(target)?;
                self.analyze_expression(index)?;
            }
            Expr::Assignment(_, value) => {
                self.analyze_expression(value)?;
            }
            Expr::CompoundAssignment(_, target, value) => {
                self.analyze_expression(target)?;
                self.analyze_expression(value)?;
            }
            Expr::StructLiteral(type_name, fields) => {
                if !self.entity_fields.contains_key(type_name) {
                    self.errors.push(CompileError {
                        message: format!("Tipo não definido: {}", type_name),
                        line: 0,
                        column: 0,
                        filename: String::new(),
                    });
                }
                for field in fields {
                    self.analyze_expression(&field.value)?;
                }
            }
            Expr::ArrayLiteral(elements) => {
                for elem in elements {
                    self.analyze_expression(elem)?;
                }
            }
            Expr::Ternary(cond, then, else_) => {
                self.analyze_expression(cond)?;
                self.analyze_expression(then)?;
                self.analyze_expression(else_)?;
            }
            Expr::Cast(expr, _) => {
                self.analyze_expression(expr)?;
            }
            Expr::Closure(closure) => {
                self.push_scope(ScopeType::Block);
                for param in &closure.params {
                    self.add_symbol(
                        &param.name,
                        SymbolKind::Param,
                        param.param_type.clone(),
                        Visibility::Private,
                        true,
                    )?;
                }
                self.analyze_block(&closure.body)?;
                self.pop_scope();
            }
            Expr::Block(block) => {
                self.analyze_block(block)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn add_symbol(
        &mut self,
        name: &str,
        kind: SymbolKind,
        symbol_type: Type,
        visibility: Visibility,
        _defined: bool,
    ) -> Result<(), CompileError> {
        let scope = &mut self.scopes[self.current_scope];

        if scope.symbols.contains_key(name) {
            self.errors.push(CompileError {
                message: format!("Símbolo já definido neste escopo: {}", name),
                line: 0,
                column: 0,
                filename: String::new(),
            });
            return Ok(());
        }

        scope.symbols.insert(
            name.to_string(),
            Symbol {
                name: name.to_string(),
                kind,
                symbol_type,
                visibility,
                line: 0,
                column: 0,
            },
        );

        Ok(())
    }

    fn lookup_symbol(&self, name: &str) -> bool {
        let mut scope_idx = Some(self.current_scope);

        while let Some(idx) = scope_idx {
            let scope = &self.scopes[idx];
            if scope.symbols.contains_key(name) {
                return true;
            }
            scope_idx = scope.parent;
        }

        false
    }

    fn push_scope(&mut self, scope_type: ScopeType) {
        let new_scope = Scope {
            parent: Some(self.current_scope),
            symbols: HashMap::new(),
            scope_type,
        };
        self.scopes.push(new_scope);
        self.current_scope = self.scopes.len() - 1;
    }

    fn pop_scope(&mut self) {
        if let Some(parent) = self.scopes[self.current_scope].parent {
            self.current_scope = parent;
        }
    }
}

fn builtin_types() -> Vec<(&'static str, Type)> {
    vec![
        ("i8", Type::Int8),
        ("i16", Type::Int16),
        ("i32", Type::Int32),
        ("i64", Type::Int64),
        ("i128", Type::Int128),
        ("u8", Type::UInt8),
        ("u16", Type::UInt16),
        ("u32", Type::UInt32),
        ("u64", Type::UInt64),
        ("u128", Type::UInt128),
        ("f32", Type::Float32),
        ("f64", Type::Float64),
        ("bool", Type::Bool),
        ("char", Type::Char),
        ("str", Type::Str),
        ("String", Type::String),
        ("void", Type::Void),
    ]
}

pub fn analyze(ast: &ASTNode) -> Result<ASTNode, CompileError> {
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze(ast)
}
